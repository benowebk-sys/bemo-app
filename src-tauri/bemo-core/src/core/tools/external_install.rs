//! Ferramentas externas que o app instala sob demanda (Tesseract, LibreOffice,
//! Everything `es`, `fd`, KDE Connect). Cada uma tem URL oficial fixada e o
//! SHA-256 calculado do arquivo real. Regra fail-closed: se o tamanho ou o
//! hash não conferem, o download é descartado e nada é instalado.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{anyhow, bail};
use serde::Serialize;

use crate::core::dependencies::{
    bin_name, binary_download_client, find_tool, managed_bin_dir, replace_managed_binary,
};
use crate::core::tools::{download_to, report, temp_dir, ProgressFn};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// zip oficial com o executável dentro; o executável vai para a pasta gerenciada.
    ZipExe,
    /// instalador NSIS, silencioso (`/S`), com elevação do Windows.
    NsisSetup,
    /// pacote MSI, silencioso (`msiexec /qn`), com elevação do Windows.
    MsiSetup,
}

pub struct Spec {
    pub id: &'static str,
    pub name: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub size: u64,
    pub kind: Kind,
    pub file_name: &'static str,
}

/// Tabela fixada. Hashes calculados dos arquivos baixados das URLs oficiais
/// (Tesseract conferido também pelo release do GitHub; fd pelo digest do release).
pub const SPECS: &[Spec] = &[
    Spec {
        id: "tesseract",
        name: "Tesseract OCR 5.4.0",
        url: "https://github.com/UB-Mannheim/tesseract/releases/download/v5.4.0.20240606/tesseract-ocr-w64-setup-5.4.0.20240606.exe",
        sha256: "c885fff6998e0608ba4bb8ab51436e1c6775c2bafc2559a19b423e18678b60c9",
        size: 50175248,
        kind: Kind::NsisSetup,
        file_name: "tesseract-setup.exe",
    },
    Spec {
        id: "libreoffice",
        name: "LibreOffice 26.8.3",
        url: "https://download.documentfoundation.org/libreoffice/stable/26.8.3/win/x86_64/LibreOffice_26.8.3_Win_x86-64.msi",
        sha256: "0e6918c273eabbdbbd800ee0dacbbf130a14c13c2e4cec861b06dd59e015bf94",
        size: 376311808,
        kind: Kind::MsiSetup,
        file_name: "libreoffice.msi",
    },
    Spec {
        id: "es",
        name: "Everything es 1.1.1.40",
        url: "https://www.voidtools.com/ES-1.1.1.40.x64.zip",
        sha256: "a4e0f429c03f7b768cf777ad25a55c10c1b82ff06d5cae4ac52925b7b19b16ec",
        size: 119132,
        kind: Kind::ZipExe,
        file_name: "es.zip",
    },
    Spec {
        id: "fd",
        name: "fd 10.5.2",
        url: "https://github.com/sharkdp/fd/releases/download/v10.5.2/fd-v10.5.2-x86_64-pc-windows-msvc.zip",
        sha256: "7edac75ef96b7e9a01ebb251a21ee86ea365a09adcfb865f1ec3346a906153b6",
        size: 1564536,
        kind: Kind::ZipExe,
        file_name: "fd.zip",
    },
    Spec {
        id: "kdeconnect",
        name: "KDE Connect 26.08.2",
        url: "https://download.kde.org/stable/release-service/26.08.2/windows/kdeconnect-kde-windows-cl-msvc2022-x86_64.exe",
        sha256: "5a3536bd37673599aab651ca12715a6efcf5a7a1323306c4f979edcca052b7d3",
        size: 94478088,
        kind: Kind::NsisSetup,
        file_name: "kdeconnect-setup.exe",
    },
];

/// Arquivo extra que precisa ficar junto da ferramenta (idioma do Tesseract).
pub struct DataFile {
    pub url: &'static str,
    pub sha256: &'static str,
    pub size: u64,
    pub file_name: &'static str,
}

/// Dados extras por ferramenta. O Tesseract do instalador oficial traz inglês;
/// o árabe vem deste arquivo oficial do projeto tessdata_fast.
pub const EXTRA_DATA: &[(&str, DataFile)] = &[(
    "tesseract",
    DataFile {
        url: "https://github.com/tesseract-ocr/tessdata_fast/raw/main/ara.traineddata",
        sha256: "e3206d3dc87fd50c24a0fb9f01838615911d25168f4e64415244b67d2bb3e729",
        size: 1432056,
        file_name: "ara.traineddata",
    },
)];

pub fn extra_data(id: &str) -> Option<&'static DataFile> {
    EXTRA_DATA.iter().find(|(k, _)| *k == id).map(|(_, d)| d)
}

pub fn spec(id: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|s| s.id == id)
}

#[derive(Serialize, Clone, Debug)]
pub struct ExternalStatus {
    pub id: String,
    pub installed: bool,
    pub path: Option<String>,
    pub installable: bool,
}

/// Onde a ferramenta aparece depois de instalada. Mesmos caminhos que os
/// módulos de cada ferramenta já procuram.
pub async fn locate(id: &str) -> Option<PathBuf> {
    match id {
        "tesseract" => crate::core::tools::ocr::locate().await,
        "libreoffice" => crate::core::tools::pdf::find_soffice().await,
        "es" => find_tool("es").await,
        "fd" => find_tool("fd").await,
        "kdeconnect" => crate::core::tools::kdeconnect::locate().await,
        _ => None,
    }
}

pub async fn status(id: &str) -> anyhow::Result<ExternalStatus> {
    let spec = spec(id).ok_or_else(|| anyhow!("ferramenta desconhecida: {}", id))?;
    let path = locate(spec.id).await;
    Ok(ExternalStatus {
        id: spec.id.to_string(),
        installed: path.is_some(),
        path: path.map(|p| p.to_string_lossy().to_string()),
        installable: cfg!(target_os = "windows"),
    })
}

fn sha256_file(path: &Path) -> anyhow::Result<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect())
}

/// Confere tamanho e SHA-256. Qualquer erro de leitura conta como "nao confere".
fn verify_file(path: &Path, size: u64, sha256: &str) -> bool {
    match std::fs::metadata(path) {
        Ok(meta) if meta.len() == size => sha256_file(path)
            .map(|d| d.eq_ignore_ascii_case(sha256))
            .unwrap_or(false),
        _ => false,
    }
}

fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// Script (PowerShell) que roda o instalador do Tesseract em silêncio e depois
/// copia o arquivo de idioma árabe para a pasta tessdata do programa.
/// Salvo com BOM UTF-8 para aceitar caminhos com letras árabes.
fn write_tesseract_script(
    work: &Path,
    setup: &Path,
    data: &Path,
    data_name: &str,
) -> anyhow::Result<PathBuf> {
    let lines = [
        "$ErrorActionPreference = 'Stop'".to_string(),
        format!(
            "$p = Start-Process -FilePath {} -ArgumentList '/S' -Wait -PassThru",
            ps_quote(&setup.to_string_lossy())
        ),
        "if ($p.ExitCode -ne 0) { exit $p.ExitCode }".to_string(),
        "$dir = Join-Path $env:ProgramFiles 'Tesseract-OCR\\tessdata'".to_string(),
        "New-Item -ItemType Directory -Force -Path $dir | Out-Null".to_string(),
        format!(
            "Copy-Item -LiteralPath {} -Destination (Join-Path $dir {}) -Force",
            ps_quote(&data.to_string_lossy()),
            ps_quote(data_name)
        ),
        "exit 0".to_string(),
    ];
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(lines.join("\r\n").as_bytes());
    bytes.extend_from_slice(b"\r\n");
    let script = work.join("tesseract-install.ps1");
    std::fs::write(&script, bytes)?;
    Ok(script)
}

fn extract_named(zip_bytes: &[u8], exe: &str) -> anyhow::Result<Vec<u8>> {
    use std::io::Read;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes))
        .map_err(|e| anyhow!("zip invalido: {}", e))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        if name.ends_with('/') {
            continue;
        }
        if name.rsplit('/').next() == Some(exe) {
            let mut out = Vec::new();
            entry.read_to_end(&mut out)?;
            return Ok(out);
        }
    }
    bail!("{} nao esta dentro do arquivo", exe)
}

/// Roda o instalador como administrador (UAC) e espera o fim, com limite de tempo.
async fn run_elevated(program: &str, args: &[String], timeout_secs: u64) -> anyhow::Result<()> {
    let quote = |s: &str| format!("'{}'", s.replace('\'', "''"));
    let arg_list = args
        .iter()
        .map(|a| quote(a.as_str()))
        .collect::<Vec<_>>()
        .join(",");
    let script = format!(
        "$ErrorActionPreference='Stop'; $p = Start-Process -FilePath {} -ArgumentList {} -Verb RunAs -Wait -PassThru; exit $p.ExitCode",
        quote(program),
        arg_list
    );
    let mut cmd = crate::core::process::command("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        script.as_str(),
    ])
    .kill_on_drop(true);
    let mut child = cmd.spawn()?;
    let status = tokio::time::timeout(Duration::from_secs(timeout_secs), child.wait())
        .await
        .map_err(|_| anyhow!("o instalador passou do tempo limite"))??;
    if !status.success() {
        bail!(
            "o instalador terminou com erro (codigo {:?})",
            status.code()
        );
    }
    Ok(())
}

/// Instala a ferramenta: baixa da URL oficial, confere tamanho e SHA-256 e
/// instala. Devolve o caminho onde a ferramenta foi encontrada depois.
pub async fn install(id: &str, progress: ProgressFn) -> anyhow::Result<PathBuf> {
    if !cfg!(target_os = "windows") {
        bail!("instalacao pelo app so existe no Windows");
    }
    let spec = spec(id).ok_or_else(|| anyhow!("ferramenta desconhecida: {}", id))?;
    if let Some(existing) = locate(spec.id).await {
        return Ok(existing);
    }

    let work = temp_dir().join("external").join(spec.id);
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work)?;
    let file = work.join(spec.file_name);

    let client = binary_download_client(1800)?;
    download_to(&client, spec.url, &file, &progress, spec.id).await?;

    report(&progress, spec.id, "verify", 0, None, None);
    if !verify_file(&file, spec.size, spec.sha256) {
        let _ = std::fs::remove_dir_all(&work);
        bail!(
            "{}: o arquivo baixado nao confere com o valor fixado; descartado",
            spec.name
        );
    }

    let extra = match extra_data(spec.id) {
        Some(data) => {
            let path = work.join(data.file_name);
            download_to(&client, data.url, &path, &progress, spec.id).await?;
            report(&progress, spec.id, "verify", 0, None, None);
            if !verify_file(&path, data.size, data.sha256) {
                let _ = std::fs::remove_dir_all(&work);
                bail!(
                    "{}: o arquivo de idioma baixado nao confere com o valor fixado; descartado",
                    spec.name
                );
            }
            Some((path, data))
        }
        None => None,
    };

    report(&progress, spec.id, "install", 0, None, None);
    match spec.kind {
        Kind::ZipExe => {
            let data = std::fs::read(&file)?;
            let exe = bin_name(spec.id);
            let bytes = extract_named(&data, &exe)?;
            let dir =
                managed_bin_dir().ok_or_else(|| anyhow!("pasta de dados do app indisponivel"))?;
            std::fs::create_dir_all(&dir)?;
            let target = dir.join(&exe);
            let temp = dir.join(format!("{}.new", exe));
            std::fs::write(&temp, &bytes)?;
            replace_managed_binary(&temp, &target)?;
        }
        Kind::NsisSetup => match extra {
            Some((data_path, data)) => {
                let script = write_tesseract_script(&work, &file, &data_path, data.file_name)?;
                let args = vec![
                    "-NoProfile".to_string(),
                    "-NonInteractive".to_string(),
                    "-ExecutionPolicy".to_string(),
                    "Bypass".to_string(),
                    "-File".to_string(),
                    format!("\"{}\"", script.to_string_lossy()),
                ];
                run_elevated("powershell.exe", &args, 1800).await?;
            }
            None => {
                let path = file.to_string_lossy().to_string();
                run_elevated(&path, &["/S".to_string()], 1800).await?;
            }
        },
        Kind::MsiSetup => {
            let path = file.to_string_lossy().to_string();
            let args = vec![
                "/i".to_string(),
                format!("\"{}\"", path),
                "/qn".to_string(),
                "/norestart".to_string(),
            ];
            run_elevated("msiexec.exe", &args, 3600).await?;
        }
    }

    let found = locate(spec.id).await.ok_or_else(|| {
        anyhow!(
            "{} foi instalado, mas nao foi encontrado no lugar esperado",
            spec.name
        )
    })?;
    report(&progress, spec.id, "done", 0, None, None);
    let _ = std::fs::remove_dir_all(&work);
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_well_formed() {
        for s in SPECS {
            assert!(s.url.starts_with("https://"), "{}", s.id);
            assert_eq!(s.sha256.len(), 64, "{}", s.id);
            assert!(s.sha256.bytes().all(|b| b.is_ascii_hexdigit()), "{}", s.id);
            assert!(s.size > 0, "{}", s.id);
        }
        assert_eq!(SPECS.len(), 5);
    }

    #[test]
    fn extra_data_is_well_formed() {
        for (id, d) in EXTRA_DATA {
            assert!(spec(id).is_some(), "{}", id);
            assert!(d.url.starts_with("https://"), "{}", id);
            assert_eq!(d.sha256.len(), 64, "{}", id);
            assert!(d.size > 0, "{}", id);
        }
    }

    #[test]
    fn ps_quote_doubles_single_quotes() {
        assert_eq!(ps_quote("a'b"), "'a''b'");
    }
}
