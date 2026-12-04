<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onDestroy, onMount } from "svelte";
  import { t } from "$lib/i18n";
  import { onToolProgress, pct, type ToolProgress } from "$lib/tools/rt";

  type Status = { id: string; installed: boolean; path: string | null; installable: boolean };

  let { id, note = "", onchange = () => {} }: { id: string; note?: string; onchange?: () => void } = $props();

  let status = $state<Status | null>(null);
  let busy = $state(false);
  let failed = $state(false);
  let prog = $state<ToolProgress | null>(null);
  let unlisten: (() => void) | undefined;

  let stageText = $derived(
    prog?.stage === "verify"
      ? (String($t("tools.external.stage_verify")))
      : prog?.stage === "install"
        ? (String($t("tools.external.stage_install")))
        : ""
  );

  async function load() {
    try {
      status = await invoke<Status>("tool_external_status", { id });
    } catch (e) {
      console.warn("external status", e);
    }
  }

  async function install() {
    if (busy) return;
    busy = true;
    failed = false;
    prog = null;
    try {
      await invoke("tool_external_install", { id });
      await load();
      onchange();
    } catch (e) {
      console.warn("external install", e);
      failed = true;
    } finally {
      busy = false;
    }
  }

  onMount(async () => {
    unlisten = await onToolProgress((p) => {
      if (p.id === id) prog = p;
    });
    await load();
  });
  onDestroy(() => unlisten?.());
</script>

{#if status}
  <div class="ext-install">
    {#if status.installed}
      <span class="tag tag-success">{$t("tools.common.installed")}</span>
    {:else if status.installable}
      <div class="btn-row">
        <button class="btn btn-primary btn-sm" type="button" disabled={busy} onclick={install}>
          {busy ? $t("tools.common.installing") : $t("tools.common.install")}
        </button>
        <span class="dim">{$t("tools.external.note_official")}</span>
      </div>
      {#if busy}
        {#if pct(prog) !== null}
          <div class="progress"><div class="progress-fill" style:width="{pct(prog) ?? 0}%"></div></div>
        {/if}
        {#if stageText}<div class="dim">{stageText}</div>{/if}
        <div class="dim">{$t("tools.external.uac")}</div>
      {/if}
      {#if failed}<div class="tag tag-warning">{$t("tools.external.failed")}</div>{/if}
    {:else}
      <div class="dim">{$t("tools.external.not_windows")}</div>
    {/if}
    {#if !status.installed && note}<div class="dim">{note}</div>{/if}
  </div>
{/if}

<style>
  .ext-install { margin-top: var(--space-2); display: grid; gap: var(--space-2); }
  .progress { margin-top: var(--space-1); }
</style>
