//! In-app sign-in for Instagram and Facebook.
//!
//! Chrome and Edge on Windows encrypt their cookies with App-Bound keys that the bundled
//! engine cannot read, so a login in those browsers never reaches a listing. Bemo opens its
//! own sign-in window instead. Once the member is signed in there, Bemo reads the session
//! cookies from that window through the webview API (nothing is decrypted) and saves them in
//! the Netscape format the engine reads, under the app's cookies folder. The listing and the
//! downloads already look for that file, so they use the session without any further step.

use super::{atomic_write, bemo_ai_dir};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{command, AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

/// How long the watcher waits for the member to finish signing in.
const SIGN_IN_WAIT: Duration = Duration::from_secs(15 * 60);
/// How often the sign-in window is checked for a logged-in session.
const SIGN_IN_POLL: Duration = Duration::from_secs(2);

/// A site Bemo can sign in to, with the cookies that prove a real login.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignInSite {
    pub platform: &'static str,
    pub name: &'static str,
    pub host: &'static str,
    pub login_url: &'static str,
    pub home_url: &'static str,
    /// Every one of these cookies must be present for the login to count.
    pub required: &'static [&'static str],
}

const SITES: [SignInSite; 2] = [
    SignInSite {
        platform: "instagram",
        name: "Instagram",
        host: "instagram.com",
        login_url: "https://www.instagram.com/accounts/login/",
        home_url: "https://www.instagram.com/",
        required: &["sessionid"],
    },
    SignInSite {
        platform: "facebook",
        name: "Facebook",
        host: "facebook.com",
        login_url: "https://www.facebook.com/login/",
        home_url: "https://www.facebook.com/",
        required: &["c_user", "xs"],
    },
];

pub fn site_for(platform: &str) -> Option<SignInSite> {
    SITES
        .iter()
        .copied()
        .find(|site| site.platform.eq_ignore_ascii_case(platform.trim()))
}

/// One cookie as the sign-in window reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    pub secure: bool,
}

/// The window only returns cookies for the site's own address, so an empty domain
/// is taken as the site. Anything else must sit under the site's host.
fn is_on_site(site: &SignInSite, domain: &str) -> bool {
    let domain = domain.trim().trim_start_matches('.').to_ascii_lowercase();
    domain.is_empty() || domain == site.host || domain.ends_with(&format!(".{}", site.host))
}

fn has_session(site: &SignInSite, cookies: &[SessionCookie]) -> bool {
    site.required.iter().all(|needed| {
        cookies
            .iter()
            .any(|c| c.name == *needed && !c.value.is_empty() && is_on_site(site, &c.domain))
    })
}

/// A Netscape field cannot hold a tab or a line break.
fn is_safe_field(text: &str) -> bool {
    !text.chars().any(|ch| matches!(ch, '\t' | '\n' | '\r'))
}

/// Netscape cookies.txt text for the site, or None when the login cookies are missing.
/// A logged-out window must not replace a session that was saved earlier.
pub fn netscape_for_site(site: &SignInSite, cookies: &[SessionCookie]) -> Option<String> {
    if !has_session(site, cookies) {
        return None;
    }
    let mut lines = vec!["# Netscape HTTP Cookie File".to_string()];
    let mut seen: Vec<(String, String)> = Vec::new();
    for cookie in cookies {
        if cookie.name.is_empty()
            || !is_on_site(site, &cookie.domain)
            || !is_safe_field(&cookie.name)
            || !is_safe_field(&cookie.value)
        {
            continue;
        }
        let path = if cookie.path.trim().is_empty() {
            "/"
        } else {
            cookie.path.trim()
        };
        if !is_safe_field(path) || seen.iter().any(|(n, p)| *n == cookie.name && p == path) {
            continue;
        }
        seen.push((cookie.name.clone(), path.to_string()));
        // Domain, include subdomains, path, secure, expiry (0 = session), name, value.
        lines.push(format!(
            ".{}\tTRUE\t{}\t{}\t0\t{}\t{}",
            site.host,
            path,
            if cookie.secure { "TRUE" } else { "FALSE" },
            cookie.name,
            cookie.value
        ));
    }
    Some(lines.join("\n") + "\n")
}

/// Reads the cookies back out of a Netscape cookies.txt text.
pub fn parse_netscape(text: &str) -> Vec<SessionCookie> {
    text.lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            if fields.len() != 7 {
                return None;
            }
            Some(SessionCookie {
                name: fields[5].to_string(),
                value: fields[6].to_string(),
                domain: fields[0].to_string(),
                path: fields[2].to_string(),
                secure: fields[3] == "TRUE",
            })
        })
        .collect()
}

/// The file the listing and the downloads read for this site (see find_candidate_cookie).
pub fn cookie_file_in(bemo_dir: &Path, site: &SignInSite) -> PathBuf {
    bemo_dir
        .join("cookies")
        .join(format!("{}_cookies.txt", site.host))
}

fn save_session(bemo_dir: &Path, site: &SignInSite, text: &str) -> Result<(), String> {
    let path = cookie_file_in(bemo_dir, site);
    atomic_write(&path, text)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn window_label(site: &SignInSite) -> String {
    format!("bemo-ai-signin-{}", site.platform)
}

fn unsupported() -> String {
    "Sign-in is not available for this site".to_string()
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SignInStatus {
    pub platform: String,
    /// A saved session file with the login cookies is present.
    pub signed_in: bool,
    /// The sign-in window is open and the member has not finished yet.
    pub waiting: bool,
}

/// Opens Bemo's own sign-in window for the site. Once the login cookies appear,
/// the session is saved and the window closes by itself.
#[command]
pub async fn bemo_ai_sign_in_open(app: AppHandle, platform: String) -> Result<(), String> {
    let site = site_for(&platform).ok_or_else(unsupported)?;
    let label = window_label(&site);
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.set_focus();
        return Ok(());
    }
    let login =
        tauri::Url::parse(site.login_url).map_err(|_| "Sign-in could not start".to_string())?;
    let _window = WebviewWindowBuilder::new(&app, label.as_str(), WebviewUrl::External(login))
        .title(format!("Sign in to {}", site.name))
        .inner_size(1000.0, 760.0)
        .build()
        .map_err(|_| "Sign-in window could not open".to_string())?;
    let bemo_dir = bemo_ai_dir()?;
    let watcher_app = app.clone();
    // The cookie reads run on their own thread, never on the command or main thread.
    thread::spawn(move || watch_sign_in(watcher_app, label, site, bemo_dir));
    Ok(())
}

fn watch_sign_in(app: AppHandle, label: String, site: SignInSite, bemo_dir: PathBuf) {
    let Ok(home) = tauri::Url::parse(site.home_url) else {
        return;
    };
    let started = Instant::now();
    while started.elapsed() < SIGN_IN_WAIT {
        thread::sleep(SIGN_IN_POLL);
        // The window is gone when the member closed it: stop watching.
        let Some(window) = app.get_webview_window(&label) else {
            return;
        };
        let Ok(cookies) = window.cookies_for_url(home.clone()) else {
            continue;
        };
        let found: Vec<SessionCookie> = cookies
            .iter()
            .map(|c| SessionCookie {
                name: c.name().to_string(),
                value: c.value().to_string(),
                domain: c.domain().unwrap_or("").to_string(),
                path: c.path().unwrap_or("").to_string(),
                secure: c.secure().unwrap_or(false),
            })
            .collect();
        if let Some(text) = netscape_for_site(&site, &found) {
            if save_session(&bemo_dir, &site, &text).is_ok() {
                let _ = window.close();
                return;
            }
        }
    }
}

/// Reports whether a session is saved for the site and whether a sign-in window is open.
#[command]
pub async fn bemo_ai_sign_in_status(
    app: AppHandle,
    platform: String,
) -> Result<SignInStatus, String> {
    let site = site_for(&platform).ok_or_else(unsupported)?;
    let waiting = app.get_webview_window(&window_label(&site)).is_some();
    let signed_in = match fs::read_to_string(cookie_file_in(&bemo_ai_dir()?, &site)) {
        Ok(text) => has_session(&site, &parse_netscape(&text)),
        Err(_) => false,
    };
    Ok(SignInStatus {
        platform: site.platform.to_string(),
        signed_in,
        waiting,
    })
}

/// Removes the saved session for the site and closes its sign-in window if one is open.
/// The member's login in the Bemo window itself is not touched.
#[command]
pub async fn bemo_ai_sign_in_remove(app: AppHandle, platform: String) -> Result<(), String> {
    let site = site_for(&platform).ok_or_else(unsupported)?;
    if let Some(window) = app.get_webview_window(&window_label(&site)) {
        let _ = window.close();
    }
    let path = cookie_file_in(&bemo_ai_dir()?, &site);
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("Could not remove the saved sign-in".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cookie(name: &str, value: &str, domain: &str) -> SessionCookie {
        SessionCookie {
            name: name.to_string(),
            value: value.to_string(),
            domain: domain.to_string(),
            path: "/".to_string(),
            secure: true,
        }
    }

    #[test]
    fn logged_out_window_writes_nothing() {
        let site = site_for("instagram").unwrap();
        let anonymous = vec![cookie("csrftoken", "abc", ".instagram.com")];
        assert!(netscape_for_site(&site, &anonymous).is_none());
        assert!(netscape_for_site(&site, &[]).is_none());
    }

    #[test]
    fn instagram_session_is_written_in_the_engine_format() {
        let site = site_for("Instagram").unwrap();
        let cookies = vec![
            cookie("sessionid", "123%3Aabc", ".instagram.com"),
            cookie("csrftoken", "tok", "www.instagram.com"),
            cookie("other", "x", ".example.com"),
            cookie("bad", "a\tb", ".instagram.com"),
        ];
        let text = netscape_for_site(&site, &cookies).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "# Netscape HTTP Cookie File");
        assert_eq!(lines.len(), 3);
        assert_eq!(
            lines[1],
            ".instagram.com\tTRUE\t/\tTRUE\t0\tsessionid\t123%3Aabc"
        );
        assert!(lines.iter().skip(1).all(|l| l.split('\t').count() == 7));
        assert!(!text.contains("example.com") && !text.contains("bad"));
    }

    #[test]
    fn facebook_needs_both_login_cookies() {
        let site = site_for("facebook").unwrap();
        assert!(netscape_for_site(&site, &[cookie("c_user", "1", ".facebook.com")]).is_none());
        let both = [
            cookie("c_user", "1", ".facebook.com"),
            cookie("xs", "2", ".facebook.com"),
        ];
        assert!(netscape_for_site(&site, &both).is_some());
    }

    #[test]
    fn written_file_reads_back_as_a_session() {
        let site = site_for("instagram").unwrap();
        let text = netscape_for_site(&site, &[cookie("sessionid", "v", ".instagram.com")]).unwrap();
        assert!(has_session(&site, &parse_netscape(&text)));
        assert!(!has_session(
            &site,
            &parse_netscape("# Netscape HTTP Cookie File\n")
        ));
    }

    #[test]
    fn file_name_is_the_one_the_listing_reads() {
        let site = site_for("facebook").unwrap();
        assert_eq!(
            cookie_file_in(Path::new("/app/bemo_ai"), &site),
            Path::new("/app/bemo_ai/cookies/facebook.com_cookies.txt")
        );
    }

    #[test]
    fn listing_finds_the_saved_session_file() {
        let base = std::env::temp_dir().join(format!("bemo-signin-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let site = site_for("instagram").unwrap();
        let text = netscape_for_site(&site, &[cookie("sessionid", "v", ".instagram.com")]).unwrap();
        save_session(&base, &site, &text).unwrap();
        let found =
            crate::commands::bemo_ai::cookies::find_candidate_cookie("instagram", None, &base);
        assert_eq!(found, Some(cookie_file_in(&base, &site)));
        let _ = fs::remove_dir_all(&base);
    }
}
