<script lang="ts">
  import { onMount } from "svelte";
  import { getVersion } from "@tauri-apps/api/app";
  import { t } from "$lib/i18n";
  import DialogContainer from "$components/dialog/DialogContainer.svelte";
  import changelogText from "../../../CHANGELOG.md?raw";

  // Release notes ship inside the app (no network call): one file per release, CHANGELOG.md as fallback.
  const releaseNoteFiles = import.meta.glob("../../../release-notes/*.txt", {
    query: "?raw",
    import: "default",
    eager: true,
  }) as Record<string, string>;

  const VERSION_KEY = "bemo-downloader.whats_new.last_version";

  let isOpen = $state(false);
  let version = $state("");
  let notes = $state<string[]>([]);

  function notesFor(current: string): string[] {
    const file = Object.entries(releaseNoteFiles).find(([path]) => path.endsWith(`/${current}.txt`));
    if (file && file[1].trim()) return [file[1].trim()];

    // CHANGELOG.md: the bullets under the "## <version>" heading.
    const lines = changelogText.split("\n");
    const start = lines.findIndex((line) => line.trim() === `## ${current}`);
    if (start < 0) return [];
    const items: string[] = [];
    for (const line of lines.slice(start + 1)) {
      if (line.startsWith("## ")) break;
      if (line.startsWith("- ")) items.push(line.slice(2).replace(/\*\*|`/g, ""));
    }
    return items;
  }

  onMount(() => {
    void (async () => {
      const current = await getVersion().catch(() => "");
      if (!current) return;

      let last: string | null = null;
      try {
        last = localStorage.getItem(VERSION_KEY);
      } catch {}
      if (last === current) return;

      // Remember the version first, so the dialog shows once per version even if it is never closed.
      try {
        localStorage.setItem(VERSION_KEY, current);
      } catch {}

      const found = notesFor(current);
      if (found.length === 0) return;
      version = current;
      notes = found;
      isOpen = true;
    })();
  });
</script>

<DialogContainer bind:isOpen titleId="whats-new-title">
  <div class="whats-new-header">
    <h2 id="whats-new-title">{$t("whats_new.title", { version })}</h2>
  </div>

  <div class="whats-new-body">
    <ul>
      {#each notes as note}
        <li>{note}</li>
      {/each}
    </ul>
  </div>

  <div class="whats-new-footer">
    <button class="btn btn-primary btn-lg" onclick={() => (isOpen = false)}>
      {$t("whats_new.close")}
    </button>
  </div>
</DialogContainer>

<style>
  .whats-new-header {
    padding: 20px 24px 4px;
  }

  .whats-new-header h2 {
    margin: 0;
    font-size: 17px;
    font-weight: 600;
    color: var(--secondary);
  }

  .whats-new-body {
    padding: 8px 24px 16px;
    color: var(--secondary);
    font-size: 13px;
    line-height: 1.55;
    max-height: 50vh;
    overflow-y: auto;
  }

  .whats-new-body ul {
    margin: 0;
    padding-inline-start: 18px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .whats-new-body li {
    color: var(--tertiary);
    font-size: var(--text-sm);
  }

  .whats-new-footer {
    display: flex;
    justify-content: flex-end;
    padding: 8px 20px 20px;
  }
</style>
