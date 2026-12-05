use super::args::UA;
use super::bemo_ai_dir;
use super::cookies::resolve_active_cookies;
use super::dispatcher::detect_platform_name;
use super::fetcher::{ensure_latest_gallery_dl, resolve_gallery_dl};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::process::{Command, Stdio};
use std::time::Duration;
use tauri::command;

/// The engine counts files (not posts) for --range. This window is wide enough
/// to reach the newest posts of a large account, where each post can hold several files.
const LIST_FILE_RANGE: &str = "1-3000";
/// Post cap applied after the file window is grouped into posts.
pub const MAX_POSTS: usize = 1000;

/// Facebook "share" links (facebook.com/share/...) are short redirects. The engine
/// does not recognise them and stops with "Unsupported URL", so they are followed first.
pub fn is_facebook_share_link(url: &str) -> bool {
    url.to_ascii_lowercase().contains("facebook.com/share/")
}

/// True when a landing address is a profile page (not a login, media or share page).
fn is_profile_landing(landing: &str) -> bool {
    let Ok(parsed) = url::Url::parse(landing) else {
        return false;
    };
    let Some(host) = parsed.host_str().map(|h| h.to_ascii_lowercase()) else {
        return false;
    };
    if !(host == "facebook.com" || host.ends_with(".facebook.com")) {
        return false;
    }
    let first = parsed
        .path_segments()
        .and_then(|mut segments| segments.find(|s| !s.is_empty()))
        .map(|s| s.to_ascii_lowercase());
    let blocked = [
        "share",
        "login",
        "login.php",
        "checkpoint",
        "recover",
        "help",
        "watch",
        "reel",
        "photo",
        "photo.php",
        "permalink.php",
        "groups",
        "events",
        "pages",
    ];
    match first {
        Some(segment) => !blocked.contains(&segment.as_str()),
        None => false,
    }
}

/// Facebook answers crawler-style requests with the redirect to the real profile.
/// Browser-style requests can get an error page instead, so both are tried in turn.
const FACEBOOK_CRAWLER_UA: &str =
    "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)";
/// Share links can hop once or twice before the profile address.
const MAX_SHARE_HOPS: usize = 3;

/// The profile address without tracking parameters.
/// profile.php keeps its query, because the id is in the query.
fn profile_address(mut landing: url::Url) -> String {
    let is_profile_php = landing.path().eq_ignore_ascii_case("/profile.php");
    landing.set_fragment(None);
    if !is_profile_php {
        landing.set_query(None);
    }
    landing.to_string()
}

/// Follows the redirects of a share link one hop at a time, without the client's
/// automatic redirect following. Automatic following ends on Facebook's login wall
/// (login/?next=<profile>), which is not a profile, so the profile address is read
/// from the redirect itself.
async fn follow_share_hops(link: &str, user_agent: &str) -> Option<String> {
    let client = crate::core::http_client::apply_global_proxy(reqwest::Client::builder())
        .timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(user_agent)
        .build()
        .ok()?;
    let mut current = url::Url::parse(link).ok()?;
    for _ in 0..MAX_SHARE_HOPS {
        let response = client.get(current.clone()).send().await.ok()?;
        let location = response
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())?
            .to_string();
        let next = current.join(&location).ok()?;
        if is_profile_landing(next.as_str()) {
            return Some(profile_address(next));
        }
        if !is_facebook_share_link(next.as_str()) {
            return None;
        }
        current = next;
    }
    None
}

/// Follows a Facebook share link and returns the profile address it points to.
/// Returns None when the link does not point to a profile, so the caller can refuse it.
pub async fn resolve_facebook_share_link(link: &str) -> Option<String> {
    let link = link.trim();
    for user_agent in [FACEBOOK_CRAWLER_UA, UA] {
        if let Some(profile) = follow_share_hops(link, user_agent).await {
            return Some(profile);
        }
    }
    None
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ListedPost {
    pub id: String,
    pub permalink: String,
    pub caption: String,
    pub date: Option<String>,
    pub thumbnail: Option<String>,
    pub media_count: u32,
    pub has_photo: bool,
    pub has_video: bool,
}

fn str_field(meta: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| match meta.get(*key) {
        Some(Value::String(s)) if !s.trim().is_empty() => Some(s.trim().to_string()),
        _ => None,
    })
}

/// A metadata field that may be a string or a number (TikTok ids are numbers).
fn id_field(meta: &Value, key: &str) -> Option<String> {
    match meta.get(key) {
        Some(Value::String(s)) if !s.trim().is_empty() => Some(s.trim().to_string()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    }
}

/// TikTok file records carry no post link, so the post page is built from the
/// author's unique id and the video id. The web address also serves photo posts.
fn tiktok_permalink(meta: &Value) -> Option<String> {
    let user = str_field(meta, &["user"])?;
    let id = id_field(meta, "id")?;
    Some(format!("https://www.tiktok.com/@{}/video/{}", user, id))
}

/// Reads the "-J" (dump JSON, resolved, no download) output of the engine and groups
/// the file messages by post permalink, keeping the order they first appear.
pub fn parse_listing(stdout: &str, platform: &str) -> Vec<ListedPost> {
    let mut order: Vec<String> = Vec::new();
    let mut posts: HashMap<String, ListedPost> = HashMap::new();

    for line in stdout.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line.trim()) else {
            continue;
        };
        let Some(arr) = value.as_array() else {
            continue;
        };
        // gallery-dl message code 3 is a file URL (Message.Url); its metadata object follows it.
        if arr.first().and_then(Value::as_u64) != Some(3) {
            continue;
        }
        let Some(meta) = arr.get(2).filter(|m| m.is_object()) else {
            continue;
        };

        let shortcode = str_field(meta, &["post_shortcode", "shortcode"]);
        let permalink = match shortcode {
            Some(code) if platform.eq_ignore_ascii_case("instagram") => {
                format!("https://www.instagram.com/p/{}/", code)
            }
            _ => match str_field(meta, &["post_url"]) {
                Some(url) => url,
                None if platform.eq_ignore_ascii_case("tiktok") => match tiktok_permalink(meta) {
                    Some(url) => url,
                    None => continue,
                },
                None => continue,
            },
        };

        let ext = str_field(meta, &["extension"])
            .unwrap_or_default()
            .to_ascii_lowercase();
        let is_video = matches!(ext.as_str(), "mp4" | "mov" | "webm" | "m4v");

        let entry = posts.entry(permalink.clone()).or_insert_with(|| {
            order.push(permalink.clone());
            ListedPost {
                id: permalink.clone(),
                permalink: permalink.clone(),
                caption: String::new(),
                date: None,
                thumbnail: None,
                media_count: 0,
                has_photo: false,
                has_video: false,
            }
        });

        entry.media_count += 1;
        if is_video {
            entry.has_video = true;
        } else {
            entry.has_photo = true;
        }
        if entry.caption.is_empty() {
            entry.caption = str_field(meta, &["description", "caption"]).unwrap_or_default();
        }
        if entry.date.is_none() {
            entry.date = str_field(meta, &["date"]);
        }
        if entry.thumbnail.is_none() {
            entry.thumbnail = str_field(meta, &["display_url", "thumbnail_url"]);
        }
    }

    order
        .into_iter()
        .filter_map(|key| posts.remove(&key))
        .take(MAX_POSTS)
        .collect()
}

/// A listing with no posts is only a real empty account when the engine ran cleanly.
/// A non-zero exit, or an error line in the engine log, means the read itself failed.
pub fn listing_read_failed(posts_empty: bool, exit_ok: bool, log: &str) -> bool {
    if !posts_empty {
        return false;
    }
    let log_has_error = log.to_ascii_lowercase().contains("error]");
    !exit_ok || log_has_error
}

/// Lists the recent posts of a profile without downloading anything.
/// Returns the plain code "LISTING_FAILED" when the engine cannot read the profile.
/// Returns an empty list only when the read succeeded and the account has no posts.
#[command]
pub async fn bemo_ai_list_profile_posts(
    url: String,
    cookies_file: Option<String>,
) -> Result<Vec<ListedPost>, String> {
    let app_dir = bemo_ai_dir()?;
    let gallery_bin = match resolve_gallery_dl(&app_dir) {
        Some(p) => p,
        None => ensure_latest_gallery_dl(&app_dir).await?,
    };

    let url = if is_facebook_share_link(&url) {
        resolve_facebook_share_link(&url)
            .await
            .ok_or_else(|| "LISTING_FAILED".to_string())?
    } else {
        url
    };

    let platform = detect_platform_name(&url);
    let settings_path = app_dir.join("app_settings.json");
    let browser_setting: Option<String> = std::fs::read_to_string(&settings_path)
        .ok()
        .and_then(|c| serde_json::from_str::<super::AppSettings>(&c).ok())
        .and_then(|s| s.browser_cookies);

    let resolved = resolve_active_cookies(
        platform,
        cookies_file.as_deref(),
        browser_setting.as_deref(),
        &app_dir,
    );

    // "-J" (not "-j") so the engine follows the profile's queued sub-pages
    // (for example Instagram /posts/ and TikTok posts). With "-j" only the queue
    // lines come back, so no file records are listed and the profile looks empty.
    let mut args: Vec<String> = vec![
        "-J".to_string(),
        "--range".to_string(),
        LIST_FILE_RANGE.to_string(),
        "-o".to_string(),
        format!("user-agent={}", UA),
        "--sleep-request".to_string(),
        "1.5".to_string(),
    ];
    if let Some(path) = resolved.cookie_file_path() {
        args.push("--cookies".to_string());
        args.push(path.to_string_lossy().to_string());
    }
    if let Some(browser) = resolved.browser_arg() {
        args.push("--cookies-from-browser".to_string());
        args.push(browser.to_string());
    }
    args.push(url);

    let output = tauri::async_runtime::spawn_blocking(move || {
        let mut cmd = Command::new(&gallery_bin);
        cmd.args(&args).stdin(Stdio::null());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
        cmd.output()
    })
    .await
    .map_err(|_| "LISTING_FAILED".to_string())?
    .map_err(|_| "LISTING_FAILED".to_string())?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let log = String::from_utf8_lossy(&output.stderr);
    let posts = parse_listing(&stdout, platform);
    if listing_read_failed(posts.is_empty(), output.status.success(), &log) {
        return Err("LISTING_FAILED".to_string());
    }
    Ok(posts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_files_by_post_and_flags_types() {
        let stdout = concat!(
            "[2, {\"username\": \"demo\"}]\n",
            "[3, \"https://cdn/a.jpg\", {\"post_shortcode\": \"ABC\", \"extension\": \"jpg\", ",
            "\"description\": \"hello  there\", \"date\": \"2024-01-02 03:04:05\", ",
            "\"display_url\": \"https://cdn/t.jpg\"}]\n",
            "[3, \"https://cdn/v.mp4\", {\"shortcode\": \"ABC\", \"extension\": \"mp4\"}]\n",
            "[3, \"https://cdn/b.jpg\", {\"shortcode\": \"DEF\", \"extension\": \"jpg\"}]\n",
            "not json\n",
        );
        let posts = parse_listing(stdout, "Instagram");
        assert_eq!(posts.len(), 2);
        assert_eq!(posts[0].permalink, "https://www.instagram.com/p/ABC/");
        assert_eq!(posts[0].media_count, 2);
        assert!(posts[0].has_photo && posts[0].has_video);
        assert_eq!(posts[0].caption, "hello  there");
        assert_eq!(posts[0].thumbnail.as_deref(), Some("https://cdn/t.jpg"));
        assert!(posts[1].has_photo && !posts[1].has_video);
    }

    #[test]
    fn groups_tiktok_files_by_video_page() {
        let stdout = concat!(
            "[3, \"https://cdn/1.jpg\", {\"user\": \"demo\", \"id\": 7301234567890, ",
            "\"extension\": \"jpg\", \"date\": \"2025-01-02 03:04:05\"}]\n",
            "[3, \"https://cdn/2.jpg\", {\"user\": \"demo\", ",
            "\"id\": \"7301234567890\", \"extension\": \"jpg\"}]\n",
            "[3, \"https://cdn/3.mp4\", {\"user\": \"demo\", \"id\": 7301234567891, \"extension\": \"mp4\"}]\n",
            "[3, \"https://cdn/4.mp4\", {\"extension\": \"mp4\"}]\n",
            "[6, \"https://www.tiktok.com/@demo/video/7301234567892\", {\"id\": 7301234567892}]\n",
        );
        let posts = parse_listing(stdout, "TikTok");
        assert_eq!(posts.len(), 2);
        assert_eq!(
            posts[0].permalink,
            "https://www.tiktok.com/@demo/video/7301234567890"
        );
        assert_eq!(posts[0].media_count, 2);
        assert!(posts[0].has_photo && !posts[0].has_video);
        assert_eq!(posts[0].date.as_deref(), Some("2025-01-02 03:04:05"));
        assert_eq!(
            posts[1].permalink,
            "https://www.tiktok.com/@demo/video/7301234567891"
        );
        assert!(posts[1].has_video);
    }

    #[test]
    fn recognises_facebook_share_links() {
        assert!(is_facebook_share_link(
            "https://www.facebook.com/share/1AbCdEfG/"
        ));
        assert!(is_facebook_share_link(
            "https://m.facebook.com/share/1AbCdEfG"
        ));
        assert!(!is_facebook_share_link("https://www.facebook.com/zuck"));
        assert!(!is_facebook_share_link(
            "https://www.instagram.com/share/x/"
        ));
    }

    #[test]
    fn profile_address_drops_share_tracking_parameters() {
        let landing = url::Url::parse("https://www.facebook.com/CBCEgypt?rdid=1").unwrap();
        assert_eq!(
            profile_address(landing),
            "https://www.facebook.com/CBCEgypt"
        );
        let php = url::Url::parse("https://www.facebook.com/profile.php?id=1000&rdid=x").unwrap();
        assert_eq!(
            profile_address(php),
            "https://www.facebook.com/profile.php?id=1000&rdid=x"
        );
    }

    #[test]
    fn share_link_never_resolves_to_the_share_or_home_address() {
        // A share link must land on a profile, not the share page, the login wall or the home page.
        assert!(!is_profile_landing(
            "https://www.facebook.com/share/1E8oBGndok/"
        ));
        assert!(!is_profile_landing(
            "https://www.facebook.com/login/?next=https%3A%2F%2Fwww.facebook.com%2FCBCEgypt"
        ));
        assert!(!is_profile_landing("https://facebook.com/"));
        assert!(is_profile_landing(
            "https://www.facebook.com/CBCEgypt?rdid=abc"
        ));
    }

    #[test]
    fn accepts_only_profile_landing_pages() {
        assert!(is_profile_landing("https://www.facebook.com/zuck/"));
        assert!(is_profile_landing(
            "https://www.facebook.com/profile.php?id=100000123456789"
        ));
        assert!(!is_profile_landing(
            "https://www.facebook.com/share/1AbCdEfG/"
        ));
        assert!(!is_profile_landing(
            "https://www.facebook.com/login/?next=x"
        ));
        assert!(!is_profile_landing("https://www.facebook.com/reel/123"));
        assert!(!is_profile_landing("https://www.facebook.com/"));
        assert!(!is_profile_landing("https://example.com/zuck"));
        assert!(!is_profile_landing("not a url"));
    }

    #[test]
    fn empty_listing_is_failed_only_when_the_read_failed() {
        // A clean run with no posts is a real empty account.
        assert!(!listing_read_failed(true, true, "[instagram][info] done\n"));
        // A failed exit, or an error line in the log, is a failed read.
        assert!(listing_read_failed(true, false, ""));
        assert!(listing_read_failed(
            true,
            true,
            "[instagram][error] Login required\n"
        ));
        // Posts that were read are never a failure, even if the run ended badly.
        assert!(!listing_read_failed(
            false,
            false,
            "[instagram][error] partial\n"
        ));
    }
}
