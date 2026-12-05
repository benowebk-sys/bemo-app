<script lang="ts">
  import { t } from "$lib/i18n";
  import {
    getUpdateState,
    downloadUpdate,
    installUpdate,
    isUpdateOffered,
    updateProgressPercent,
  } from "$lib/stores/updater-store.svelte";

  const update = getUpdateState();
  const percent = $derived(updateProgressPercent());
  // Dismissing hides the bar for this version until the next launch; the Settings dot stays.
  let dismissedVersion = $state<string | null>(null);
  const visible = $derived(isUpdateOffered() && update.version !== dismissedVersion);
</script>

{#if visible}
  <div class="update-banner" role="status" aria-live="polite">
    <span class="update-banner-text">
      {#if update.phase === "downloading"}
        {percent > 0 ? $t("about.update_downloading", { percent }) : $t("about.update_downloading_plain")}
      {:else if update.phase === "ready"}
        {$t("update_banner.ready")}
      {:else if update.phase === "installing"}
        {$t("about.update_installing")}
      {:else}
        {$t("about.update_available", { version: update.version ?? "" })}
      {/if}
    </span>
    <div class="update-banner-actions">
      {#if update.phase === "available"}
        <button type="button" class="update-banner-action" onclick={() => downloadUpdate()}>
          {$t("update_banner.update_button")}
        </button>
      {:else if update.phase === "ready"}
        <button type="button" class="update-banner-action" onclick={() => installUpdate()}>
          {$t("about.update_install_button")}
        </button>
      {/if}
      <button
        type="button"
        class="update-banner-close"
        onclick={() => (dismissedVersion = update.version)}
        aria-label={$t("update_banner.dismiss") as string}
      >
        ✕
      </button>
    </div>
  </div>
{/if}

<style>
  .update-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-block: var(--space-2) 0;
    margin-inline: 0 var(--pane-inset);
    padding: var(--space-2) var(--space-2) var(--space-2) var(--space-4);
    background: color-mix(in srgb, var(--accent) 14%, var(--pane-bg));
    color: var(--text);
    border-radius: var(--radius-lg);
    box-shadow: inset 0 0 0 var(--hairline) color-mix(in srgb, var(--accent) 40%, transparent);
    font-size: var(--text-base);
  }

  .update-banner-text {
    flex: 1;
    min-width: 0;
    font-weight: 500;
  }

  .update-banner-actions {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .update-banner-action {
    display: inline-flex;
    align-items: center;
    height: 24px;
    font: inherit;
    font-size: var(--text-sm);
    padding: 0 var(--space-3);
    border: none;
    border-radius: var(--radius-sm);
    background: var(--cta);
    color: var(--on-cta);
    font-weight: 600;
    cursor: pointer;
  }

  @media (hover: hover) {
    .update-banner-action:hover {
      background: var(--cta-hover);
    }
  }

  .update-banner-action:active {
    background: var(--cta-press);
  }

  .update-banner-action:focus-visible,
  .update-banner-close:focus-visible {
    outline: var(--focus-ring);
    outline-offset: var(--focus-ring-offset);
  }

  .update-banner-close {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    background: none;
    border: none;
    border-radius: var(--radius-sm);
    color: var(--text-muted);
    cursor: pointer;
    padding: 0;
  }

  @media (hover: hover) {
    .update-banner-close:hover {
      background: var(--fill-2);
      color: var(--text);
    }
  }
</style>
