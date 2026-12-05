import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export interface CachedAvatar {
  file_path: string;
  data_url: string;
}

export interface ResolvedProfileAvatar {
  data_url: string;
  name?: string;
}

export async function resolveFacebookAvatar(url: string): Promise<ResolvedProfileAvatar | null> {
  if (!url || typeof url !== 'string') return null;
  try {
    return await invoke<ResolvedProfileAvatar | null>('bemo_ai_resolve_facebook_avatar', { url });
  } catch {
    return null;
  }
}

export async function cacheAvatar(url: string): Promise<string> {
  if (!url || typeof url !== 'string') return '';
  const trimmed = url.trim();
  if (
    trimmed.startsWith('asset://') ||
    trimmed.startsWith('http://asset.localhost') ||
    trimmed.startsWith('data:')
  ) {
    return trimmed;
  }
  try {
    const res = await invoke<CachedAvatar>('bemo_ai_cache_avatar', { url: trimmed });
    if (res?.data_url) {
      return res.data_url;
    }
    if (res?.file_path) {
      return convertFileSrc(res.file_path);
    }
  } catch (err) {
    console.warn('[bemo_ai] Avatar caching failed, falling back to remote URL:', err);
  }
  return trimmed;
}

export interface Profile {
  url: string;
  username?: string;
  platform: string;
  added_at: number;
  last_pulled_at?: number | null;
}

export interface DownloadResult {
  success: boolean;
  message: string;
  files_count: number;
  cancelled: boolean;
}

export interface DownloadProgress {
  message: string;
  files_downloaded: number;
  stage?: string | null;
  stage_index?: number | null;
  stage_total?: number | null;
}

export interface AppSettings {
  output_directory: string | null;
  cookies_file: string | null;
  browser_cookies?: string | null;
}

export interface DetectedBrowser {
  id: string;
  name: string;
  engine: string;
  profile_dir: string;
  available: boolean;
  is_default: boolean;
}

export interface DependencyStatus {
  ok: boolean;
  message: string;
  gallery_dl_version: string | null;
  yt_dlp_version?: string | null;
  auto_provision_available?: boolean;
}

export async function checkPythonDependencies(): Promise<DependencyStatus> {
  return await invoke<DependencyStatus>('bemo_ai_check_python_dependencies');
}

export interface HttpRequestOptions {
  url: string;
  method?: string;
  headers?: Record<string, string>;
  body?: string | null;
  cookie_path?: string | null;
  timeout_ms?: number;
}

export interface HttpResponsePayload {
  status: number;
  ok: boolean;
  headers: Record<string, string>;
  body: string;
}

export async function httpFetch(options: HttpRequestOptions): Promise<HttpResponsePayload> {
  return await invoke<HttpResponsePayload>('bemo_ai_http_fetch', { options });
}

export async function ensureBinaries(): Promise<DependencyStatus> {
  return await invoke<DependencyStatus>('bemo_ai_ensure_binaries');
}

export async function runGalleryDlDownload(
  url: string,
  outputDir: string,
  cookiesFile: string | null,
  contentType: string,
  downloadId: string,
  skipReplies?: boolean
): Promise<DownloadResult> {
  return await invoke<DownloadResult>('bemo_ai_run_gallery_dl_download', {
    url,
    outputDir,
    cookiesFile,
    contentType,
    downloadId,
    skipReplies: skipReplies ?? null
  });
}

export interface ListedPost {
  id: string;
  permalink: string;
  caption: string;
  date: string | null;
  thumbnail: string | null;
  media_count: number;
  has_photo: boolean;
  has_video: boolean;
}

export async function listProfilePosts(url: string, cookiesFile: string | null): Promise<ListedPost[]> {
  return await invoke<ListedPost[]>('bemo_ai_list_profile_posts', { url, cookiesFile });
}

export async function cancelDownload(downloadId: string): Promise<string> {
  return await invoke<string>('bemo_ai_cancel_download', { downloadId });
}

export async function listenToDownloadProgress(
  downloadId: string,
  callback: (progress: DownloadProgress) => void
): Promise<UnlistenFn> {
  return await listen<DownloadProgress>(`download_${downloadId}`, (event) => {
    callback(event.payload);
  });
}

export async function saveAppSettings(
  outputDirectory: string | null,
  cookiesFile: string | null,
  browserCookies?: string | null
): Promise<string> {
  return await invoke<string>('bemo_ai_save_app_settings', {
    outputDirectory,
    cookiesFile,
    browserCookies: browserCookies ?? null
  });
}

export async function detectBrowsers(): Promise<DetectedBrowser[]> {
  return await invoke<DetectedBrowser[]>('bemo_ai_detect_browsers');
}

export interface SignInStatus {
  platform: string;
  signed_in: boolean;
  waiting: boolean;
}

export async function signInStatus(platform: string): Promise<SignInStatus> {
  return await invoke<SignInStatus>('bemo_ai_sign_in_status', { platform });
}

export async function signInOpen(platform: string): Promise<void> {
  await invoke('bemo_ai_sign_in_open', { platform });
}

export async function signInRemove(platform: string): Promise<void> {
  await invoke('bemo_ai_sign_in_remove', { platform });
}

export async function extractBrowserCookies(
  browserId: string,
  platform: string
): Promise<string | null> {
  return await invoke<string | null>('bemo_ai_extract_browser_cookies', {
    browserId,
    platform
  });
}

export async function loadAppSettings(): Promise<AppSettings> {
  return await invoke<AppSettings>('bemo_ai_load_app_settings');
}

export async function loadProfiles(platform: string): Promise<Profile[]> {
  return await invoke<Profile[]>('bemo_ai_load_profiles', { platform });
}

export async function saveProfile(platform: string, url: string): Promise<string> {
  return await invoke<string>('bemo_ai_save_profile', { platform, url });
}

export async function deleteProfile(platform: string, profileUrl: string): Promise<string> {
  return await invoke<string>('bemo_ai_delete_profile', { platform, profileUrl });
}

export function generateDownloadId(): string {
  return `dl_${Date.now()}_${Math.random().toString(36).slice(2, 11)}`;
}

export interface BemoAiMediaRecord {
  id: string;
  platform: string;
  post_id: string;
  author?: string | null;
  url: string;
  file_path: string;
  file_size?: number | null;
  sha256?: string | null;
  downloaded_at: number;
}

export interface ReconcileResult {
  checked: number;
  removed: number;
}

export async function loadBemoAiHistory(
  platform?: string | null,
  limit = 50,
  offset = 0
): Promise<BemoAiMediaRecord[]> {
  return await invoke<BemoAiMediaRecord[]>('bemo_ai_get_history', {
    platform: platform ?? null,
    limit,
    offset,
  });
}

export async function reconcileBemoAiDisk(): Promise<ReconcileResult> {
  return await invoke<ReconcileResult>('bemo_ai_reconcile_disk');
}

export async function deleteBemoAiHistoryRecord(id: string): Promise<boolean> {
  return await invoke<boolean>('bemo_ai_delete_history_record', { id });
}

export interface PullResult {
  success: boolean;
  profile_url: string;
  platform: string;
  username?: string | null;
  files_downloaded: number;
  message: string;
  early_exited: boolean;
}

export interface PullBatchProgress {
  current_index: number;
  total: number;
  profile_url: string;
  platform: string;
  username?: string | null;
  files_downloaded: number;
  status: string;
}

export interface PullBatchSummary {
  total: number;
  succeeded: number;
  failed: number;
  total_downloaded: number;
  results: PullResult[];
}

export async function pullCreator(
  profileUrl: string,
  platform: string,
  contentType = 'all',
  earlyExitThreshold = 5,
  downloadId?: string
): Promise<PullResult> {
  return await invoke<PullResult>('bemo_ai_pull_creator', {
    profileUrl,
    platform,
    contentType,
    earlyExitThreshold,
    downloadId: downloadId ?? null,
  });
}

export async function pullAllCreators(
  platform?: string | null,
  contentType = 'all',
  earlyExitThreshold = 5
): Promise<PullBatchSummary> {
  return await invoke<PullBatchSummary>('bemo_ai_pull_all_creators', {
    platform: platform ?? null,
    contentType,
    earlyExitThreshold,
  });
}
