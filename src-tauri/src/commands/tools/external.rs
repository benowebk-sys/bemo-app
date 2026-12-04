use bemo_core::core::tools::external_install::{self, ExternalStatus};

use super::{err, progress};

#[tauri::command]
pub async fn tool_external_status(id: String) -> Result<ExternalStatus, String> {
    external_install::status(&id).await.map_err(err)
}

#[tauri::command]
pub async fn tool_external_install(app: tauri::AppHandle, id: String) -> Result<String, String> {
    external_install::install(&id, progress(&app))
        .await
        .map(|p| p.to_string_lossy().to_string())
        .map_err(err)
}
