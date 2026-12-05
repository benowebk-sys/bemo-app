import { get } from "svelte/store";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { t } from "$lib/i18n";
import { showToast } from "$lib/stores/toast-store.svelte";

// In-app updates: the app asks the release endpoint in tauri.conf.json for a
// newer signed version. Offline or no release yet is not an error at startup.

export type UpdatePhase =
  | "idle"
  | "checking"
  | "up-to-date"
  | "available"
  | "downloading"
  | "ready"
  | "installing"
  | "error";

export interface UpdateState {
  phase: UpdatePhase;
  version: string | null;
  downloaded: number;
  total: number | null;
  errorKey: string | null;
}

const CHECK_TIMEOUT_MS = 20_000;
const STARTUP_DELAY_MS = 8_000;

let pending: Update | null = null;
let startupScheduled = false;

const state: UpdateState = $state({
  phase: "idle",
  version: null,
  downloaded: 0,
  total: null,
  errorKey: null,
});

export function getUpdateState(): UpdateState {
  return state;
}

export function isUpdateBusy(): boolean {
  return state.phase === "checking" || state.phase === "downloading" || state.phase === "installing";
}

// A newer version was found and is not installed yet (drives the banner and the Settings dot).
export function isUpdateOffered(): boolean {
  return ["available", "downloading", "ready", "installing"].includes(state.phase);
}

export function updateProgressPercent(): number {
  if (!state.total || state.total <= 0) return 0;
  return Math.min(100, Math.round((state.downloaded / state.total) * 100));
}

async function releasePending(): Promise<void> {
  const old = pending;
  pending = null;
  if (old) {
    await old.close().catch(() => {});
  }
}

export async function checkForUpdates({ silent = false }: { silent?: boolean } = {}): Promise<void> {
  if (isUpdateBusy() || state.phase === "ready") return;

  state.phase = "checking";
  state.errorKey = null;
  try {
    const found = await check({ timeout: CHECK_TIMEOUT_MS });
    await releasePending();
    if (!found) {
      state.phase = "up-to-date";
      state.version = null;
      return;
    }
    pending = found;
    state.version = found.version;
    state.phase = "available";
    if (silent) {
      showToast("info", get(t)("about.update_toast", { version: found.version }));
    }
  } catch {
    if (silent) {
      // Offline or no release reachable: stay quiet at startup.
      state.phase = "idle";
    } else {
      state.phase = "error";
      state.errorKey = "about.update_error_check";
    }
  }
}

export async function downloadUpdate(): Promise<void> {
  const update = pending;
  if (!update || state.phase !== "available") return;

  state.phase = "downloading";
  state.downloaded = 0;
  state.total = null;
  state.errorKey = null;
  try {
    await update.download((event) => {
      if (event.event === "Started") {
        state.total = event.data.contentLength ?? null;
      } else if (event.event === "Progress") {
        state.downloaded += event.data.chunkLength;
      }
    });
    state.phase = "ready";
  } catch {
    state.phase = "error";
    state.errorKey = "about.update_error_download";
  }
}

export async function installUpdate(): Promise<void> {
  const update = pending;
  if (!update || state.phase !== "ready") return;

  state.phase = "installing";
  state.errorKey = null;
  try {
    // On Windows the installer takes over and the app exits here.
    await update.install();
    await relaunch();
  } catch {
    state.phase = "error";
    state.errorKey = "about.update_error_install";
  }
}

export function scheduleStartupUpdateCheck(): void {
  if (startupScheduled) return;
  startupScheduled = true;
  if (import.meta.env.DEV) return;
  setTimeout(() => {
    void checkForUpdates({ silent: true });
  }, STARTUP_DELAY_MS);
}
