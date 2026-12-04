use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use anyhow::anyhow;

pub fn is_flatpak() -> bool {
    std::path::Path::new("/.flatpak-info").exists() || std::env::var("FLATPAK_ID").is_ok()
}

pub fn managed_bin_dir() -> Option<PathBuf> {
    Some(crate::core::paths::app_data_dir()?.join("bin"))
}

/// Verificação de integridade dos binários gerenciados.
///
/// Regra: **fail-closed**. Se a origem publica um hash e ele não confere, ou
/// se o hash esperado não pôde ser obtido de uma origem que sabidamente o
/// publica, o binário é descartado.
pub mod integrity {
    use anyhow::anyhow;

    pub fn sha256_hex(bytes: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(bytes);
        hasher
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect()
    }

    fn is_sha256(candidate: &str) -> bool {
        candidate.len() == 64 && candidate.bytes().all(|b| b.is_ascii_hexdigit())
    }

    /// Lê um arquivo estilo `sha256sum`: `<64-hex><espaços>[*]<nome>`.
    /// Linha em branco ou malformada é pulada — não interrompe a busca.
    pub fn parse_sha256sums(text: &str, asset: &str) -> Option<String> {
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            let (Some(hash), Some(name)) = (parts.next(), parts.next()) else {
                continue;
            };
            let name = name.trim_start_matches('*');
            if name == asset && is_sha256(hash) {
                return Some(hash.to_lowercase());
            }
        }
        None
    }

    /// Arquivo `.sha256sum` de asset único (o Deno publica um por asset).
    pub fn parse_single_sha256(text: &str) -> Option<String> {
        let first = text.split_whitespace().next()?;
        is_sha256(first).then(|| first.to_lowercase())
    }

    /// `digest` da API de releases do GitHub, no formato `sha256:<hex>`.
    pub fn parse_github_digest(digest: &str) -> Option<String> {
        let hex = digest.trim().strip_prefix("sha256:")?;
        is_sha256(hex).then(|| hex.to_lowercase())
    }

    pub fn verify_sha256(bytes: &[u8], expected: &str, label: &str) -> anyhow::Result<()> {
        let actual = sha256_hex(bytes);
        if actual == expected.to_lowercase() {
            tracing::info!("[integrity] {} verificado (sha256 confere)", label);
            return Ok(());
        }
        Err(anyhow!(
            "{}: hash nao confere — esperado {}, obtido {}. Download descartado.",
            label,
            expected,
            actual
        ))
    }

    /// Busca o hash esperado num arquivo de sums remoto. `Err` quando a origem
    /// publica sums mas não conseguimos obtê-los — o chamador deve abortar.
    pub async fn expected_from_sums_url(
        client: &reqwest::Client,
        sums_url: &str,
        asset: &str,
    ) -> anyhow::Result<String> {
        let response = client
            .get(sums_url)
            .send()
            .await
            .map_err(|e| anyhow!("nao foi possivel buscar {}: {}", sums_url, e))?;
        if !response.status().is_success() {
            return Err(anyhow!(
                "nao foi possivel buscar {}: HTTP {}",
                sums_url,
                response.status()
            ));
        }
        let text = response
            .text()
            .await
            .map_err(|e| anyhow!("corpo ilegivel de {}: {}", sums_url, e))?;
        parse_sha256sums(&text, asset)
            .or_else(|| parse_single_sha256(&text))
            .ok_or_else(|| anyhow!("{} nao esta listado em {}", asset, sums_url))
    }
}

pub fn bin_name(tool: &str) -> String {
    if cfg!(target_os = "windows") {
        format!("{}.exe", tool)
    } else {
        tool.to_string()
    }
}

/// Traduz o nome interno da ferramenta para o nome que a UI e o arquivo de
/// overrides usam. `find_tool` recebe "ffmpeg"; a tabela mostra "FFmpeg".
fn override_name(tool: &str) -> &str {
    match tool {
        "ffmpeg" => "FFmpeg",
        "yt-dlp" => "yt-dlp",
        other => other,
    }
}

pub async fn find_tool(tool: &str) -> Option<PathBuf> {
    find_tool_with_source(tool).await.map(|(path, _)| path)
}

/// Like `find_tool` but also returns a source tag: "flatpak", "managed", or "system".
/// Returns `None` if the tool is not found anywhere.
pub async fn find_tool_with_source(tool: &str) -> Option<(PathBuf, &'static str)> {
    // Issue #222. Antes de tudo: o caminho que o usuario escolheu. "custom" e
    // uma origem propria para a tabela de dependencias poder mostrar de onde o
    // binario veio, em vez de mentir "managed".
    if let Some(custom) = crate::core::binary_overrides::get(override_name(tool)) {
        return Some((custom, "custom"));
    }
    // yt-dlp tem resolução própria (zipapp + Python, onefile, PATH) e o
    // resultado fica em cache: rodar `--version` no onefile aqui custava um
    // bootstrap de 12 s a cada abertura da tela de dependências.
    if tool == "yt-dlp" {
        if let Some(path) = crate::core::ytdlp::find_ytdlp_cached().await {
            let managed = managed_bin_dir()
                .map(|d| path.starts_with(&d))
                .unwrap_or(false);
            let source = if cfg!(target_os = "linux") && path.starts_with("/app/bin") {
                "flatpak"
            } else if managed {
                "managed"
            } else {
                "system"
            };
            return Some((path, source));
        }
    }
    let name = bin_name(tool);
    let version_flag = version_flag_for(tool);

    #[cfg(target_os = "linux")]
    {
        let flatpak_path = PathBuf::from("/app/bin").join(&name);
        if flatpak_path.exists() {
            return Some((flatpak_path, "flatpak"));
        }
    }

    // Check managed bin dir
    if let Some(managed_path) = managed_bin_dir().map(|d| d.join(&name)) {
        if managed_path.exists() {
            let check = {
                let managed = managed_path.clone();
                let vf = version_flag.to_string();
                tokio::task::spawn_blocking(move || {
                    crate::core::process::std_command(&managed)
                        .arg(&vf)
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status()
                        .ok()
                        .filter(|s| s.success())
                })
                .await
                .ok()
                .flatten()
            };
            if check.is_some() {
                return Some((managed_path, "managed"));
            }
        }
    }

    // System PATH
    let result = {
        let name2 = name.clone();
        let vf = version_flag.to_string();
        tokio::task::spawn_blocking(move || {
            crate::core::process::std_command(&name2)
                .arg(&vf)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .ok()
                .filter(|s| s.success())
        })
        .await
        .ok()
        .flatten()
    };

    if result.is_some() {
        let abs = resolve_absolute_path(&name);
        return Some((abs, "system"));
    }

    None
}

/// Resolve a bare binary name to its absolute path via `where` (Windows)
/// or `which` (Unix). Returns the original name as fallback.
pub(crate) fn resolve_absolute_path(bin_name: &str) -> PathBuf {
    let finder = if cfg!(target_os = "windows") {
        "where"
    } else {
        "which"
    };
    if let Ok(output) = crate::core::process::std_command(finder)
        .arg(bin_name)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .output()
    {
        if output.status.success() {
            if let Some(line) = String::from_utf8_lossy(&output.stdout).lines().next() {
                let path = line.trim();
                if !path.is_empty() {
                    return PathBuf::from(path);
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        for dir in &["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] {
            let candidate = PathBuf::from(dir).join(bin_name);
            if candidate.is_file() {
                return candidate;
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        for dir in &["/usr/local/bin", "/usr/bin", "/bin"] {
            let candidate = PathBuf::from(dir).join(bin_name);
            if candidate.is_file() {
                return candidate;
            }
        }
    }

    PathBuf::from(bin_name)
}

fn version_flag_for(tool: &str) -> &'static str {
    match tool {
        "ffmpeg" | "ffprobe" => "-version",
        _ => "--version",
    }
}

/// Read the version string from a tool binary at a known path.
/// This avoids re-running tool discovery when the path is already known.
pub async fn check_version_at_path(path: &std::path::Path, tool: &str) -> Option<String> {
    // `yt-dlp --version` custa um bootstrap inteiro do PyInstaller (72 MB
    // extraídos); com a fila cheia isso levou 13 a 94 s. A versão só muda
    // quando o arquivo muda, então (caminho, mtime) é uma chave segura.
    let mtime = std::fs::metadata(path).ok().and_then(|m| m.modified().ok());
    let key = (path.to_path_buf(), mtime);
    if let Ok(cache) = version_cache().lock() {
        if let Some(v) = cache.get(&key) {
            return Some(v.clone());
        }
    }
    let version = check_version_at_path_uncached(path, tool).await?;
    if let Ok(mut cache) = version_cache().lock() {
        cache.insert(key, version.clone());
    }
    Some(version)
}

type VersionKey = (PathBuf, Option<std::time::SystemTime>);

fn version_cache() -> &'static std::sync::Mutex<std::collections::HashMap<VersionKey, String>> {
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<VersionKey, String>>,
    > = std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

async fn check_version_at_path_uncached(path: &std::path::Path, tool: &str) -> Option<String> {
    let version_flag = version_flag_for(tool);
    let path = path.to_path_buf();
    let vf = version_flag.to_string();
    let output = tokio::task::spawn_blocking(move || {
        crate::core::ytdlp::ytdlp_std_command(&path)
            .arg(&vf)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
    })
    .await
    .ok()?
    .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let first_line = stdout.lines().next().unwrap_or("");

    if tool == "ffmpeg" || tool == "ffprobe" {
        first_line.split_whitespace().nth(2).map(|s| s.to_string())
    } else if tool == "aria2c" {
        first_line.split_whitespace().nth(2).map(|s| s.to_string())
    } else {
        Some(first_line.trim().to_string())
    }
}

pub async fn check_version(tool: &str) -> Option<String> {
    let _timer_start = std::time::Instant::now();
    let path = find_tool(tool).await?;
    let result = check_version_at_path(&path, tool).await;
    tracing::debug!(
        "[perf] check_version({}) took {:?}",
        tool,
        _timer_start.elapsed()
    );
    result
}

pub fn replace_managed_binary(
    temp: &std::path::Path,
    target: &std::path::Path,
) -> anyhow::Result<()> {
    if !target.exists() {
        std::fs::rename(temp, target)
            .map_err(|e| anyhow!("Failed to move {} into place: {}", target.display(), e))?;
        return Ok(());
    }

    if cfg!(windows) {
        let file_name = target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary")
            .to_string();
        let old = target.with_file_name(format!("{}.old", file_name));
        let _ = std::fs::remove_file(&old);
        if let Err(e) = std::fs::rename(target, &old) {
            let _ = std::fs::remove_file(temp);
            return Err(anyhow!(
                "{} is in use by another process ({}). Wait for active downloads to finish or cancel them, then try again.",
                file_name,
                e
            ));
        }
        if let Err(e) = std::fs::rename(temp, target) {
            let _ = std::fs::rename(&old, target);
            let _ = std::fs::remove_file(temp);
            return Err(anyhow!("Failed to replace {}: {}", file_name, e));
        }
        let _ = std::fs::remove_file(&old);
        Ok(())
    } else {
        std::fs::rename(temp, target)
            .map_err(|e| anyhow!("Failed to replace {}: {}", target.display(), e))?;
        Ok(())
    }
}

pub async fn update_ffmpeg() -> anyhow::Result<PathBuf> {
    if is_flatpak() {
        return Err(anyhow!(
            "FFmpeg is provided by the Flatpak runtime and cannot be updated from inside the app"
        ));
    }
    let path = download_ffmpeg().await?;
    crate::core::ytdlp::reset_ffmpeg_location_cache();
    Ok(path)
}

pub async fn ensure_ffmpeg() -> anyhow::Result<PathBuf> {
    // If FFmpeg is already available (custom override, managed binary, flatpak, or system PATH),
    // return it immediately without redundant downloads.
    if let Some(path) = find_tool("ffmpeg").await {
        return Ok(path);
    }
    if is_flatpak() {
        return Err(anyhow!("FFmpeg not found in Flatpak sandbox"));
    }
    let path = download_ffmpeg().await?;
    crate::core::ytdlp::reset_ffmpeg_location_cache();
    crate::core::ffmpeg::reset_ffmpeg_available_cache();
    Ok(path)
}

async fn download_ffmpeg() -> anyhow::Result<PathBuf> {
    let bin_dir = managed_bin_dir().ok_or_else(|| anyhow!("Could not determine data directory"))?;
    std::fs::create_dir_all(&bin_dir)?;

    let ffmpeg_name = bin_name("ffmpeg");
    let ffprobe_name = bin_name("ffprobe");
    let ffmpeg_target = bin_dir.join(&ffmpeg_name);

    let downloads = ffmpeg_download_urls();

    let client = crate::core::http_client::apply_global_proxy(reqwest::Client::builder())
        .connect_timeout(std::time::Duration::from_secs(30))
        .read_timeout(std::time::Duration::from_secs(60))
        .timeout(std::time::Duration::from_secs(1200))
        .build()?;

    for (url, archive_type, pinned_sha256) in downloads {
        tracing::info!("Downloading FFmpeg component from {}", url);
        let temp_path = bin_dir.join(".ffmpeg_download.tmp");
        fetch_ffmpeg_archive(&client, url, &temp_path, pinned_sha256).await?;

        match archive_type {
            ArchiveType::Zip => {
                extract_zip_ffmpeg(&temp_path, &bin_dir, &ffmpeg_name, &ffprobe_name).await?
            }
            ArchiveType::TarXz => {
                extract_tar_xz_ffmpeg(&temp_path, &bin_dir, &ffmpeg_name, &ffprobe_name).await?
            }
        }

        let _ = std::fs::remove_file(&temp_path);
    }

    for name in [&ffmpeg_name, &ffprobe_name] {
        let staged = bin_dir.join(format!("{}.new", name));
        if staged.exists() {
            replace_managed_binary(&staged, &bin_dir.join(name))?;
        }
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(0o755);
        let _ = std::fs::set_permissions(&ffmpeg_target, perms.clone());
        let ffprobe_path = bin_dir.join(&ffprobe_name);
        if ffprobe_path.exists() {
            let _ = std::fs::set_permissions(&ffprobe_path, perms);
        }
    }

    #[cfg(target_os = "macos")]
    {
        let ffmpeg_mac = ffmpeg_target.clone();
        if let Err(e) = tokio::task::spawn_blocking(move || {
            crate::core::process::std_command("xattr")
                .args(["-d", "com.apple.quarantine"])
                .arg(&ffmpeg_mac)
                .output()
        })
        .await
        .map_err(|e| std::io::Error::other(e.to_string()))
        .and_then(|r| r)
        {
            tracing::warn!("Failed to remove quarantine from ffmpeg: {}", e);
        }
        let ffprobe_path = bin_dir.join(&ffprobe_name);
        if ffprobe_path.exists() {
            let ffprobe_mac = ffprobe_path.clone();
            if let Err(e) = tokio::task::spawn_blocking(move || {
                crate::core::process::std_command("xattr")
                    .args(["-d", "com.apple.quarantine"])
                    .arg(&ffprobe_mac)
                    .output()
            })
            .await
            .map_err(|e| std::io::Error::other(e.to_string()))
            .and_then(|r| r)
            {
                tracing::warn!("Failed to remove quarantine from ffprobe: {}", e);
            }
        }

        // Apply ad-hoc codesign on macOS (critical for Apple Silicon arm64 execution)
        let ffmpeg_mac_sign = ffmpeg_target.clone();
        let _ = tokio::task::spawn_blocking(move || {
            let _ = crate::core::process::std_command("codesign")
                .args(["-s", "-", "-f"])
                .arg(&ffmpeg_mac_sign)
                .output();
        })
        .await;
        if ffprobe_path.exists() {
            let ffprobe_mac_sign = ffprobe_path.clone();
            let _ = tokio::task::spawn_blocking(move || {
                let _ = crate::core::process::std_command("codesign")
                    .args(["-s", "-", "-f"])
                    .arg(&ffprobe_mac_sign)
                    .output();
            })
            .await;
        }
    }

    if !ffmpeg_target.exists() {
        return Err(anyhow!("FFmpeg binary not found after extraction"));
    }

    let verify = {
        let target = ffmpeg_target.clone();
        tokio::task::spawn_blocking(move || {
            crate::core::process::std_command(&target)
                .arg("-version")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
        })
        .await
        .map_err(|e| anyhow!("spawn_blocking failed: {}", e))?
    };
    match verify {
        Ok(s) if s.success() => {}
        Ok(s) => {
            return Err(anyhow!(
                "FFmpeg installed but failed to execute (exit code {})",
                s
            ))
        }
        Err(e) => return Err(anyhow!("FFmpeg installed but failed to execute: {}", e)),
    }

    tracing::info!("FFmpeg installed to {}", ffmpeg_target.display());
    Ok(ffmpeg_target)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArchiveType {
    Zip,
    TarXz,
}

/// Build do FFmpeg para Windows x64: release fixa do BtbN (imutável por tag).
/// Para trocar a versão, atualizar URL e hash juntos.
const FFMPEG_WIN64_URL: &str = "https://github.com/BtbN/FFmpeg-Builds/releases/download/autobuild-2026-11-30-12-45/ffmpeg-N-129410-g7deb6639f9-win64-gpl.zip";
const FFMPEG_WIN64_HASH: &str = "18fbb8bf7aea6afd9defd850778e71f5944131b7cab49f5e32931fe8826a3822";

/// Fonte de download do FFmpeg: URL, formato, e SHA-256 esperado (quando fixado).
pub(crate) type FfmpegSource = (&'static str, ArchiveType, Option<&'static str>);

fn ffmpeg_download_urls() -> Vec<FfmpegSource> {
    ffmpeg_download_urls_for(std::env::consts::OS, std::env::consts::ARCH)
}

pub(crate) fn ffmpeg_download_urls_for(target_os: &str, target_arch: &str) -> Vec<FfmpegSource> {
    if target_os == "windows" {
        vec![(FFMPEG_WIN64_URL, ArchiveType::Zip, Some(FFMPEG_WIN64_HASH))]
    } else if target_os == "macos" && target_arch == "aarch64" {
        vec![
            (
                "https://ffmpeg.martin-riedl.de/redirect/latest/macos/arm64/release/ffmpeg.zip",
                ArchiveType::Zip,
                None,
            ),
            (
                "https://ffmpeg.martin-riedl.de/redirect/latest/macos/arm64/release/ffprobe.zip",
                ArchiveType::Zip,
                None,
            ),
        ]
    } else if target_os == "macos" {
        vec![
            (
                "https://evermeet.cx/ffmpeg/getrelease/zip",
                ArchiveType::Zip,
                None,
            ),
            (
                "https://evermeet.cx/ffmpeg/getrelease/ffprobe/zip",
                ArchiveType::Zip,
                None,
            ),
        ]
    } else if target_arch == "aarch64" {
        vec![(
            "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-linuxarm64-gpl.tar.xz",
            ArchiveType::TarXz,
            None,
        )]
    } else {
        vec![(
            "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-linux64-gpl.tar.xz",
            ArchiveType::TarXz,
            None,
        )]
    }
}

// --- progresso do download do FFmpeg (lido pela tela de configuração) ---

static FFMPEG_DL_ACTIVE: AtomicBool = AtomicBool::new(false);
static FFMPEG_DL_DONE: AtomicU64 = AtomicU64::new(0);
static FFMPEG_DL_TOTAL: AtomicU64 = AtomicU64::new(0);

const FFMPEG_DOWNLOAD_ATTEMPTS: u32 = 3;

/// Estado do download do FFmpeg: (em andamento, bytes baixados, bytes totais).
/// `total` é 0 quando o servidor não informa o tamanho.
pub fn ffmpeg_download_progress() -> (bool, u64, u64) {
    (
        FFMPEG_DL_ACTIVE.load(Ordering::Relaxed),
        FFMPEG_DL_DONE.load(Ordering::Relaxed),
        FFMPEG_DL_TOTAL.load(Ordering::Relaxed),
    )
}

struct FfmpegDownloadGuard;

impl FfmpegDownloadGuard {
    fn start() -> Self {
        FFMPEG_DL_DONE.store(0, Ordering::Relaxed);
        FFMPEG_DL_TOTAL.store(0, Ordering::Relaxed);
        FFMPEG_DL_ACTIVE.store(true, Ordering::Relaxed);
        Self
    }
}

impl Drop for FfmpegDownloadGuard {
    fn drop(&mut self) {
        FFMPEG_DL_ACTIVE.store(false, Ordering::Relaxed);
    }
}

/// Baixa o arquivo para `dest` com tentativas, e confere o SHA-256 fixado antes
/// de qualquer extração. Falha de rede ou de hash descarta o arquivo parcial e
/// tenta de novo; depois de todas as tentativas, o erro sobe e nada é instalado.
async fn fetch_ffmpeg_archive(
    client: &reqwest::Client,
    url: &str,
    dest: &std::path::Path,
    expected_sha256: Option<&str>,
) -> anyhow::Result<()> {
    let _active = FfmpegDownloadGuard::start();
    let mut last_error = anyhow!("FFmpeg download failed");
    for attempt in 1..=FFMPEG_DOWNLOAD_ATTEMPTS {
        match fetch_ffmpeg_archive_once(client, url, dest, expected_sha256).await {
            Ok(()) => return Ok(()),
            Err(e) => {
                tracing::warn!(
                    "[dependencies] FFmpeg download attempt {}/{} failed: {}",
                    attempt,
                    FFMPEG_DOWNLOAD_ATTEMPTS,
                    e
                );
                let _ = tokio::fs::remove_file(dest).await;
                last_error = e;
                if attempt < FFMPEG_DOWNLOAD_ATTEMPTS {
                    tokio::time::sleep(std::time::Duration::from_secs(2 * attempt as u64)).await;
                }
            }
        }
    }
    Err(last_error)
}

async fn fetch_ffmpeg_archive_once(
    client: &reqwest::Client,
    url: &str,
    dest: &std::path::Path,
    expected_sha256: Option<&str>,
) -> anyhow::Result<()> {
    use sha2::{Digest, Sha256};
    use tokio::io::AsyncWriteExt;

    let mut response = client
        .get(url)
        .send()
        .await
        .map_err(|e| anyhow!("Failed to download FFmpeg: {}", describe_error(&e)))?;
    if !response.status().is_success() {
        return Err(anyhow!(
            "Failed to download FFmpeg from {}: HTTP {}",
            url,
            response.status()
        ));
    }
    FFMPEG_DL_TOTAL.store(response.content_length().unwrap_or(0), Ordering::Relaxed);
    FFMPEG_DL_DONE.store(0, Ordering::Relaxed);

    let mut file = tokio::fs::File::create(dest).await?;
    let mut hasher = Sha256::new();
    let mut written: u64 = 0;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| anyhow!("FFmpeg download interrupted: {}", describe_error(&e)))?
    {
        hasher.update(&chunk);
        file.write_all(&chunk).await?;
        written += chunk.len() as u64;
        FFMPEG_DL_DONE.store(written, Ordering::Relaxed);
    }
    file.flush().await?;
    drop(file);

    if written < 1_000_000 {
        return Err(anyhow!(
            "Downloaded FFmpeg archive is too small ({}B) — likely an error page",
            written
        ));
    }

    match expected_sha256 {
        Some(expected) => {
            let actual: String = hasher
                .finalize()
                .iter()
                .map(|b| format!("{:02x}", b))
                .collect();
            if actual != expected.to_lowercase() {
                return Err(anyhow!(
                    "FFmpeg archive checksum does not match (expected {}, got {})",
                    expected,
                    actual
                ));
            }
            tracing::info!("[integrity] FFmpeg archive verified (sha256 confere)");
        }
        None => tracing::warn!("[integrity] FFmpeg source {} has no pinned checksum", url),
    }
    Ok(())
}

async fn extract_zip_ffmpeg(
    archive_path: &std::path::Path,
    bin_dir: &std::path::Path,
    ffmpeg_name: &str,
    ffprobe_name: &str,
) -> anyhow::Result<()> {
    let archive_path = archive_path.to_path_buf();
    let bin_dir = bin_dir.to_path_buf();
    let ffmpeg_name = ffmpeg_name.to_string();
    let ffprobe_name = ffprobe_name.to_string();

    tokio::task::spawn_blocking(move || {
        let file = std::fs::File::open(&archive_path)
            .map_err(|e| anyhow!("Failed to open archive: {}", e))?;
        let mut archive =
            zip::ZipArchive::new(file).map_err(|e| anyhow!("Failed to open zip: {}", e))?;

        let targets = [ffmpeg_name.as_str(), ffprobe_name.as_str()];

        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| anyhow!("Failed to read zip entry: {}", e))?;

            let name = entry.name().to_string();
            for target in &targets {
                if name.ends_with(target) {
                    let dest = bin_dir.join(format!("{}.new", target));
                    let mut out = std::fs::File::create(&dest)?;
                    std::io::copy(&mut entry, &mut out)?;
                    break;
                }
            }
        }

        Ok::<(), anyhow::Error>(())
    })
    .await
    .map_err(|e| anyhow!("Spawn blocking failed: {}", e))??;

    Ok(())
}

async fn extract_tar_xz_ffmpeg(
    archive_path: &std::path::Path,
    bin_dir: &std::path::Path,
    ffmpeg_name: &str,
    ffprobe_name: &str,
) -> anyhow::Result<()> {
    let archive_path = archive_path.to_path_buf();
    let bin_dir = bin_dir.to_path_buf();
    let ffmpeg_name = ffmpeg_name.to_string();
    let ffprobe_name = ffprobe_name.to_string();

    tokio::task::spawn_blocking(move || {
        let file = std::fs::File::open(&archive_path)
            .map_err(|e| anyhow!("Failed to open archive: {}", e))?;
        let decompressor = xz2::read::XzDecoder::new(file);
        let mut archive = tar::Archive::new(decompressor);
        let targets = [ffmpeg_name.as_str(), ffprobe_name.as_str()];

        for entry_result in archive
            .entries()
            .map_err(|e| anyhow!("Failed to read tar entries: {}", e))?
        {
            let mut entry = entry_result.map_err(|e| anyhow!("Failed to read tar entry: {}", e))?;
            let path = entry
                .path()
                .map_err(|e| anyhow!("Failed to read entry path: {}", e))?;
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            for target in &targets {
                if file_name == *target {
                    let dest = bin_dir.join(format!("{}.new", target));
                    let mut out = std::fs::File::create(&dest)?;
                    std::io::copy(&mut entry, &mut out)?;
                    break;
                }
            }
        }
        Ok::<(), anyhow::Error>(())
    })
    .await
    .map_err(|e| anyhow!("Spawn blocking failed: {}", e))??;
    Ok(())
}

// --- aria2c ---

// --- deno (JS runtime for yt-dlp nsig challenge) ---

/// Ensures a JavaScript runtime is available for yt-dlp's YouTube nsig
/// challenge solver. Checks for any existing runtime first (Node.js, Deno,
/// Bun), then auto-downloads Deno if none is found.
pub async fn ensure_js_runtime() -> Option<PathBuf> {
    // Check system-installed runtimes first.
    for tool in &["deno", "node", "bun"] {
        if let Some(path) = find_tool(tool).await {
            tracing::info!("[dependencies] JS runtime detected: {}", path.display());
            return Some(path);
        }
    }

    // Check well-known install locations on Windows.
    #[cfg(target_os = "windows")]
    {
        if let Some((_runtime, path)) = crate::core::ytdlp::find_windows_js_runtime() {
            tracing::info!("[dependencies] JS runtime detected: {}", path.display());
            return Some(path);
        }
    }

    // No runtime found — download Deno (recommended by yt-dlp, fast, single binary).
    match download_deno().await {
        Ok(path) => {
            crate::core::ytdlp::reset_js_runtime_cache();
            tracing::info!(
                "[dependencies] Deno JS runtime installed: {}",
                path.display()
            );
            Some(path)
        }
        Err(e) => {
            tracing::warn!("Failed to download Deno JS runtime: {}", e);
            None
        }
    }
}

async fn download_deno() -> anyhow::Result<PathBuf> {
    let bin_dir = managed_bin_dir().ok_or_else(|| anyhow!("Could not determine data directory"))?;
    std::fs::create_dir_all(&bin_dir)?;

    let deno_name = bin_name("deno");
    let deno_target = bin_dir.join(&deno_name);

    if deno_target.exists() {
        return Ok(deno_target);
    }

    let url = if cfg!(target_os = "windows") {
        "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-pc-windows-msvc.zip"
    } else if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") {
            "https://github.com/denoland/deno/releases/latest/download/deno-aarch64-apple-darwin.zip"
        } else {
            "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-apple-darwin.zip"
        }
    } else if cfg!(target_arch = "aarch64") {
        "https://github.com/denoland/deno/releases/latest/download/deno-aarch64-unknown-linux-gnu.zip"
    } else {
        "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-unknown-linux-gnu.zip"
    };

    tracing::info!("Downloading Deno JS runtime from {}", url);

    let asset_name = url.rsplit('/').next().unwrap_or("deno.zip");
    let sums_url = format!("{url}.sha256sum");

    let client = binary_download_client(900)?;
    let expected_sha256 = integrity::expected_from_sums_url(&client, &sums_url, asset_name).await?;

    let archive_tmp = bin_dir.join(format!("{}.download", asset_name));
    download_file_with_retries(
        &client,
        url,
        &archive_tmp,
        "deno",
        1_000_000,
        Some(expected_sha256.as_str()),
    )
    .await?;
    let data = tokio::fs::read(&archive_tmp).await?;
    let _ = tokio::fs::remove_file(&archive_tmp).await;
    let bin_dir_clone = bin_dir.clone();
    let deno_name_clone = deno_name.clone();

    tokio::task::spawn_blocking(move || {
        let cursor = std::io::Cursor::new(&data);
        let mut archive =
            zip::ZipArchive::new(cursor).map_err(|e| anyhow!("Failed to open Deno zip: {}", e))?;

        for i in 0..archive.len() {
            let mut file = archive
                .by_index(i)
                .map_err(|e| anyhow!("Failed to read zip entry: {}", e))?;

            let name = file.name().to_string();
            if name.ends_with(&deno_name_clone) || name == "deno" || name == "deno.exe" {
                let dest = bin_dir_clone.join(&deno_name_clone);
                let mut buf = Vec::new();
                std::io::Read::read_to_end(&mut file, &mut buf)?;
                std::fs::write(&dest, &buf)?;
                break;
            }
        }

        Ok::<(), anyhow::Error>(())
    })
    .await
    .map_err(|e| anyhow!("Spawn blocking failed: {}", e))??;

    if !deno_target.exists() {
        return Err(anyhow!("Deno binary not found after extraction"));
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&deno_target, std::fs::Permissions::from_mode(0o755));
    }

    #[cfg(target_os = "macos")]
    {
        let deno_mac = deno_target.clone();
        let _ = tokio::task::spawn_blocking(move || {
            crate::core::process::std_command("xattr")
                .args(["-d", "com.apple.quarantine"])
                .arg(&deno_mac)
                .output()
        })
        .await;
    }

    tracing::info!("Deno installed to {}", deno_target.display());
    Ok(deno_target)
}

// --- shared download helpers for managed binaries ---

/// Tentativas de cada download de binário gerenciado (a primeira incluída).
const BINARY_DOWNLOAD_ATTEMPTS: u32 = 4;

/// Teto total de um download de gallery-dl (o build pesa dezenas de MB).
const GALLERYDL_TOTAL_TIMEOUT_SECS: u64 = 1_800;

/// Pasta com os binários que o instalador traz junto (`resources/bundled`).
static BUNDLED_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Registrado uma vez no setup do Tauri. Sem chamada, nada é copiado do instalador.
pub fn set_bundled_dir(dir: PathBuf) {
    let _ = BUNDLED_DIR.set(dir);
}

/// Cliente para baixar binários: conexão com teto curto, leitura com folga e um
/// teto total generoso. Nada de corte fixo de 180 s, que derrubava links lentos.
pub(crate) fn binary_download_client(total_timeout_secs: u64) -> anyhow::Result<reqwest::Client> {
    Ok(
        crate::core::http_client::apply_global_proxy(reqwest::Client::builder())
            .connect_timeout(std::time::Duration::from_secs(30))
            .read_timeout(std::time::Duration::from_secs(60))
            .timeout(std::time::Duration::from_secs(total_timeout_secs))
            .build()?,
    )
}

/// Texto do erro com a cadeia de causas. O `Display` do reqwest diz só
/// "error sending request"; a causa real (DNS, TLS, reset) fica em `source()`.
pub(crate) fn describe_error(error: &(dyn std::error::Error + 'static)) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(inner) = cause {
        let piece = inner.to_string();
        if !text.contains(&piece) {
            text.push_str(": ");
            text.push_str(&piece);
        }
        cause = inner.source();
    }
    text
}

/// Baixa `url` para `dest` em streaming, com tentativas e backoff. Com
/// `expected_sha256`, confere o hash antes de aceitar o arquivo (fail-closed).
/// Erro de rede, de tamanho ou de hash descarta o parcial e tenta de novo.
pub(crate) async fn download_file_with_retries(
    client: &reqwest::Client,
    url: &str,
    dest: &std::path::Path,
    label: &str,
    min_bytes: u64,
    expected_sha256: Option<&str>,
) -> anyhow::Result<()> {
    let mut last_error = anyhow!("{} download failed", label);
    for attempt in 1..=BINARY_DOWNLOAD_ATTEMPTS {
        match stream_file_once(client, url, dest, label, min_bytes, expected_sha256).await {
            Ok(()) => return Ok(()),
            Err(e) => {
                tracing::warn!(
                    "[download] {} attempt {}/{} failed: {:#}",
                    label,
                    attempt,
                    BINARY_DOWNLOAD_ATTEMPTS,
                    e
                );
                let _ = tokio::fs::remove_file(dest).await;
                last_error = e;
                if attempt < BINARY_DOWNLOAD_ATTEMPTS {
                    tokio::time::sleep(std::time::Duration::from_secs(2u64.pow(attempt))).await;
                }
            }
        }
    }
    Err(last_error)
}

async fn stream_file_once(
    client: &reqwest::Client,
    url: &str,
    dest: &std::path::Path,
    label: &str,
    min_bytes: u64,
    expected_sha256: Option<&str>,
) -> anyhow::Result<()> {
    use sha2::{Digest, Sha256};
    use tokio::io::AsyncWriteExt;

    let mut response = client.get(url).send().await.map_err(|e| {
        anyhow!(
            "{}: could not reach the download server ({})",
            label,
            describe_error(&e)
        )
    })?;
    if !response.status().is_success() {
        return Err(anyhow!(
            "{}: HTTP {} from {}",
            label,
            response.status(),
            url
        ));
    }

    let mut file = tokio::fs::File::create(dest).await?;
    let mut hasher = Sha256::new();
    let mut written: u64 = 0;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| anyhow!("{}: download interrupted ({})", label, describe_error(&e)))?
    {
        hasher.update(&chunk);
        file.write_all(&chunk).await?;
        written += chunk.len() as u64;
    }
    file.flush().await?;
    drop(file);

    if written < min_bytes {
        return Err(anyhow!(
            "{}: downloaded file is too small ({} bytes), likely an error page",
            label,
            written
        ));
    }
    if let Some(expected) = expected_sha256 {
        let actual: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        if actual != expected.to_lowercase() {
            return Err(anyhow!(
                "{}: checksum does not match (expected {}, got {}). Download discarded.",
                label,
                expected,
                actual
            ));
        }
        tracing::info!("[integrity] {} verificado (sha256 confere)", label);
    }
    Ok(())
}

/// gallery-dl.exe trazido pelo instalador, quando existe e tem tamanho de binário.
fn bundled_gallerydl() -> Option<PathBuf> {
    if !cfg!(target_os = "windows") {
        return None;
    }
    let path = BUNDLED_DIR.get()?.join("gallery-dl.exe");
    let size = std::fs::metadata(&path).ok()?.len();
    (size >= 1_000_000).then_some(path)
}

/// Primeira execução: copia o gallery-dl do instalador para a pasta de ferramentas,
/// para o app funcionar sem rede. Nunca sobrescreve um arquivo que já existe.
pub fn seed_bundled_gallerydl() {
    let Some(bin_dir) = managed_bin_dir() else {
        return;
    };
    let target = bin_dir.join(bin_name("gallery-dl"));
    if target.exists() {
        return;
    }
    let Some(bundled) = bundled_gallerydl() else {
        return;
    };
    if let Err(e) = std::fs::create_dir_all(&bin_dir) {
        tracing::warn!("[gallery-dl] could not create {}: {}", bin_dir.display(), e);
        return;
    }
    // Só copia se o SHA-256 do arquivo do instalador bater com o fixado (fail-closed).
    let verified = std::fs::read(&bundled)
        .map_err(anyhow::Error::from)
        .and_then(|bytes| {
            integrity::verify_sha256(&bytes, GALLERYDL_PINNED_SHA256, "gallery-dl (bundled)")
        });
    if let Err(e) = verified {
        tracing::warn!("[gallery-dl] bundled copy rejected: {:#}", e);
        return;
    }
    match std::fs::copy(&bundled, &target) {
        Ok(_) => tracing::info!("[gallery-dl] copied bundled copy to {}", target.display()),
        Err(e) => tracing::warn!("[gallery-dl] could not copy bundled copy: {}", e),
    }
}

pub async fn ensure_gallerydl() -> Option<PathBuf> {
    if let Some(path) = find_tool("gallery-dl").await {
        return Some(path);
    }

    match download_gallerydl().await {
        Ok(path) => return Some(path),
        Err(e) => tracing::warn!("Failed to download gallery-dl: {:#}", e),
    }

    None
}

pub async fn update_gallerydl() -> anyhow::Result<PathBuf> {
    if is_flatpak() {
        if let Some((_, "flatpak")) = find_tool_with_source("gallery-dl").await {
            return Err(anyhow!(
                "gallery-dl is provided by the Flatpak runtime and cannot be updated from inside the app"
            ));
        }
    }
    download_gallerydl().await
}

/// Versão fixa do gallery-dl (tag do repositório gdl-org/builds). Atualizar
/// junto com os SHA-256 abaixo: o binário só é aceito com o hash conferido.
pub const GALLERYDL_PINNED_TAG: &str = "2026.12.04";

/// SHA-256 pinados de cada build de gallery-dl da tag acima (confere com a API de releases).
#[cfg(target_os = "windows")]
pub const GALLERYDL_PINNED_SHA256: &str =
    "6fc19233b9d3cfee6697a5ba2b67a0be44d31928036b5246ff1b4a1d91b1839d";
#[cfg(target_os = "linux")]
pub const GALLERYDL_PINNED_SHA256: &str =
    "f8b360e20b7ec8b884cd799bfa90e30f51d2f13c9c5c0eaf6af6151783fe663b";
#[cfg(target_os = "macos")]
pub const GALLERYDL_PINNED_SHA256: &str =
    "019083a37a0f99c7b94491ad54f5f93b9b3fec00528ec7e44bc8466328734854";

/// Baixa o gallery-dl fixado na tag `GALLERYDL_PINNED_TAG`, com SHA-256 conferido
/// antes de aceitar o arquivo. Se o download falhar e o instalador trouxer
/// a cópia oficial, usa essa cópia; sem ela, o erro real sobe para a tela.
pub async fn download_gallerydl() -> anyhow::Result<PathBuf> {
    let bin_dir = managed_bin_dir().ok_or_else(|| anyhow!("Could not determine data directory"))?;
    std::fs::create_dir_all(&bin_dir)?;

    let target = bin_dir.join(bin_name("gallery-dl"));
    let temp_path = bin_dir.join(".gallery-dl_download.tmp");

    #[cfg(target_os = "windows")]
    let asset = "gallery-dl_windows.exe";
    #[cfg(target_os = "linux")]
    let asset = "gallery-dl_linux";
    #[cfg(target_os = "macos")]
    let asset = "gallery-dl_macos";
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    return Err(anyhow!("gallery-dl nao tem binario para este sistema"));

    #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
    let url = format!(
        "https://github.com/gdl-org/builds/releases/download/{GALLERYDL_PINNED_TAG}/{asset}"
    );

    let client = binary_download_client(GALLERYDL_TOTAL_TIMEOUT_SECS)?;
    match download_file_with_retries(
        &client,
        &url,
        &temp_path,
        "gallery-dl",
        1_000_000,
        Some(GALLERYDL_PINNED_SHA256),
    )
    .await
    {
        Ok(()) => {}
        Err(download_error) => {
            let Some(bundled) = bundled_gallerydl() else {
                return Err(download_error);
            };
            tracing::warn!(
                "[gallery-dl] download failed, using the copy shipped with the app: {:#}",
                download_error
            );
            // A cópia do instalador também precisa bater com o hash fixado.
            let bytes = std::fs::read(&bundled)
                .map_err(|e| anyhow!("Could not read the bundled gallery-dl: {}", e))?;
            integrity::verify_sha256(&bytes, GALLERYDL_PINNED_SHA256, "gallery-dl (bundled)")?;
            std::fs::write(&temp_path, &bytes)
                .map_err(|e| anyhow!("Could not copy the bundled gallery-dl into place: {}", e))?;
        }
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&temp_path, std::fs::Permissions::from_mode(0o755))?;
    }

    replace_managed_binary(&temp_path, &target)?;

    #[cfg(target_os = "macos")]
    {
        let mac_target = target.clone();
        let _ = tokio::task::spawn_blocking(move || {
            let _ = crate::core::process::std_command("xattr")
                .args(["-d", "com.apple.quarantine"])
                .arg(&mac_target)
                .output();
            let _ = crate::core::process::std_command("codesign")
                .args(["-s", "-", "-f"])
                .arg(&mac_target)
                .output();
        })
        .await;
    }

    let verify = {
        let verify_target = target.clone();
        tokio::task::spawn_blocking(move || {
            crate::core::process::std_command(&verify_target)
                .arg("--version")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
        })
        .await
        .map_err(|e| anyhow!("spawn_blocking failed: {}", e))?
    };
    match verify {
        Ok(s) if s.success() => {}
        Ok(s) => {
            return Err(anyhow!(
                "gallery-dl installed but failed to execute (exit code {})",
                s
            ))
        }
        Err(e) => return Err(anyhow!("gallery-dl installed but failed to execute: {}", e)),
    }

    tracing::info!("gallery-dl installed to {}", target.display());
    Ok(target)
}

pub async fn ensure_aria2c() -> Option<PathBuf> {
    if let Some(path) = find_tool("aria2c").await {
        return Some(path);
    }

    // Auto-download only on Windows
    #[cfg(target_os = "windows")]
    {
        match download_aria2c().await {
            Ok(path) => return Some(path),
            Err(e) => {
                tracing::warn!("Failed to download aria2c: {}", e);
            }
        }
    }

    None
}

#[cfg(target_os = "windows")]
async fn download_aria2c() -> anyhow::Result<PathBuf> {
    let bin_dir = managed_bin_dir().ok_or_else(|| anyhow!("Could not determine data directory"))?;
    std::fs::create_dir_all(&bin_dir)?;

    let aria2c_name = bin_name("aria2c");
    let aria2c_target = bin_dir.join(&aria2c_name);

    let url = "https://github.com/aria2/aria2/releases/download/release-1.37.0/aria2-1.37.0-win-64bit-build1.zip";

    let client = binary_download_client(900)?;
    let archive_tmp = bin_dir.join(format!("{}.download", aria2c_name));
    download_file_with_retries(&client, url, &archive_tmp, "aria2c", 100_000, None).await?;
    let data = tokio::fs::read(&archive_tmp).await?;
    let _ = tokio::fs::remove_file(&archive_tmp).await;
    let bin_dir_clone = bin_dir.clone();
    let aria2c_name_clone = aria2c_name.clone();

    tokio::task::spawn_blocking(move || {
        let cursor = std::io::Cursor::new(&data);
        let mut archive = zip::ZipArchive::new(cursor)
            .map_err(|e| anyhow!("Failed to open aria2c zip: {}", e))?;

        for i in 0..archive.len() {
            let mut file = archive
                .by_index(i)
                .map_err(|e| anyhow!("Failed to read zip entry: {}", e))?;

            let name = file.name().to_string();
            if name.ends_with(&aria2c_name_clone) {
                let dest = bin_dir_clone.join(&aria2c_name_clone);
                let mut buf = Vec::new();
                std::io::Read::read_to_end(&mut file, &mut buf)?;
                std::fs::write(&dest, &buf)?;
                break;
            }
        }

        Ok::<(), anyhow::Error>(())
    })
    .await
    .map_err(|e| anyhow!("Spawn blocking failed: {}", e))??;

    if !aria2c_target.exists() {
        return Err(anyhow!("aria2c binary not found after extraction"));
    }

    Ok(aria2c_target)
}

#[cfg(test)]
mod integrity_tests {
    use super::integrity::*;

    const VAZIO: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    #[test]
    fn sha256_de_vetor_conhecido() {
        assert_eq!(sha256_hex(b""), VAZIO);
    }

    #[test]
    fn verify_sha256_recusa_binario_adulterado() {
        assert!(verify_sha256(b"", VAZIO, "t").is_ok());
        assert!(verify_sha256(b"", &VAZIO.to_uppercase(), "t").is_ok());
        let erro = verify_sha256(b"binario trocado", VAZIO, "yt-dlp").unwrap_err();
        assert!(erro.to_string().contains("yt-dlp"));
    }

    #[test]
    fn linha_em_branco_nao_interrompe_a_busca_no_sums() {
        // Regressao: a versao anterior usava `?` dentro do laco, entao a
        // primeira linha vazia ou de um token so abortava a funcao inteira e o
        // asset seguinte nunca era encontrado -> instalacao sem verificacao.
        let sums = format!(
            "\n\ncomentario\n{}  yt-dlp.exe\n\n{}  yt-dlp_macos\n",
            VAZIO,
            "1".repeat(64)
        );
        assert_eq!(
            parse_sha256sums(&sums, "yt-dlp.exe").as_deref(),
            Some(VAZIO)
        );
        assert_eq!(
            parse_sha256sums(&sums, "yt-dlp_macos").as_deref(),
            Some("1".repeat(64).as_str())
        );
        assert_eq!(parse_sha256sums(&sums, "ausente"), None);
    }

    #[test]
    fn sums_aceita_marcador_binario_e_recusa_hash_invalido() {
        let bin = format!("{} *ffmpeg.zip\n", VAZIO);
        assert_eq!(parse_sha256sums(&bin, "ffmpeg.zip").as_deref(), Some(VAZIO));
        assert_eq!(parse_sha256sums("abc  yt-dlp.exe\n", "yt-dlp.exe"), None);
        assert_eq!(
            parse_sha256sums(&format!("{}  yt-dlp.exe\n", "z".repeat(64)), "yt-dlp.exe"),
            None
        );
    }

    #[test]
    fn digest_da_api_do_github() {
        assert_eq!(
            parse_github_digest(&format!("sha256:{}", VAZIO)).as_deref(),
            Some(VAZIO)
        );
        assert_eq!(parse_github_digest(VAZIO), None);
        assert_eq!(parse_github_digest("sha512:abc"), None);
    }

    #[test]
    fn ffmpeg_download_urls_per_target_architecture() {
        use super::*;

        let mac_arm = ffmpeg_download_urls_for("macos", "aarch64");
        assert_eq!(mac_arm.len(), 2);
        assert!(mac_arm[0].0.contains("arm64") && mac_arm[0].0.ends_with("ffmpeg.zip"));
        assert!(mac_arm[1].0.contains("arm64") && mac_arm[1].0.ends_with("ffprobe.zip"));
        assert_eq!(mac_arm[0].1, ArchiveType::Zip);

        let mac_intel = ffmpeg_download_urls_for("macos", "x86_64");
        assert_eq!(mac_intel.len(), 2);
        assert!(mac_intel[0].0.contains("evermeet.cx"));

        let win = ffmpeg_download_urls_for("windows", "x86_64");
        assert_eq!(win.len(), 1);
        assert!(win[0].0.contains("win64"));
        assert_eq!(win[0].1, ArchiveType::Zip);
        // Windows é o único alvo com hash fixado: release imutável do BtbN.
        assert!(win[0].0.contains("/autobuild-"));
        assert_eq!(win[0].2.map(|h| h.len()), Some(64));
        assert!(mac_arm[0].2.is_none());

        let linux_arm = ffmpeg_download_urls_for("linux", "aarch64");
        assert_eq!(linux_arm.len(), 1);
        assert!(linux_arm[0].0.contains("linuxarm64"));
        assert_eq!(linux_arm[0].1, ArchiveType::TarXz);

        let linux_x64 = ffmpeg_download_urls_for("linux", "x86_64");
        assert_eq!(linux_x64.len(), 1);
        assert!(linux_x64[0].0.contains("linux64"));
        assert_eq!(linux_x64[0].1, ArchiveType::TarXz);
    }
}
