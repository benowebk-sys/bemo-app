<script lang="ts">
    import { t } from "$lib/i18n";
    import { getVersion } from "@tauri-apps/api/app";
    // Written from the repo's own commit history (CHANGELOG.md at the repo root).
    import changelogText from "../../../../CHANGELOG.md?raw";

    let version = $state("");

    $effect(() => {
        getVersion().then((v) => { version = v; }).catch(() => {});
    });

    function escapeHtml(str: string): string {
        return str
            .replace(/&/g, "&amp;")
            .replace(/</g, "&lt;")
            .replace(/>/g, "&gt;")
            .replace(/"/g, "&quot;");
    }

    function formatInline(str: string): string {
        let result = escapeHtml(str);
        result = result.replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>");
        result = result.replace(/`(.+?)`/g, "<code>$1</code>");
        return result;
    }

    // Small renderer for the subset used in CHANGELOG.md: headings, lists, paragraphs.
    function renderMarkdown(md: string): string {
        const out: string[] = [];
        let inList = false;
        const closeList = () => {
            if (inList) {
                out.push("</ul>");
                inList = false;
            }
        };
        for (const line of md.split("\n")) {
            if (line.startsWith("# ")) {
                closeList();
                out.push(`<h2>${escapeHtml(line.slice(2))}</h2>`);
            } else if (line.startsWith("## ")) {
                closeList();
                out.push(`<h3>${escapeHtml(line.slice(3))}</h3>`);
            } else if (line.startsWith("- ") || line.startsWith("* ")) {
                if (!inList) {
                    out.push("<ul>");
                    inList = true;
                }
                out.push(`<li>${formatInline(line.slice(2))}</li>`);
            } else if (line.trim() === "") {
                closeList();
            } else {
                closeList();
                out.push(`<p>${formatInline(line)}</p>`);
            }
        }
        closeList();
        return out.join("");
    }

    const body = renderMarkdown(changelogText);
</script>

<div class="changelog-page">
    {#if version}
        <div class="changelog-version">
            <span class="changelog-version-label">{$t("about.version")}</span>
            <span class="tag tag-accent ltr-isolate" dir="ltr">{version}</span>
        </div>
    {/if}

    {#if body.trim()}
        <section class="surface-card changelog-card" aria-labelledby="changelog-title">
            <h2 id="changelog-title" class="visually-hidden">{$t("about.tab.changelog")}</h2>
            <div class="changelog-content">{@html body}</div>
        </section>
    {:else}
        <section class="surface-card changelog-card">
            <p class="changelog-empty">{$t("changelog.empty")}</p>
        </section>
    {/if}
</div>

<style>
    .changelog-page {
        display: flex;
        flex-direction: column;
        gap: var(--space-5);
    }

    .changelog-version {
        display: flex;
        align-items: center;
        justify-content: center;
        gap: var(--space-2);
    }

    .changelog-version-label {
        font-size: var(--text-sm);
        font-weight: 500;
        color: var(--text-muted);
    }

    .changelog-card {
        display: flex;
        flex-direction: column;
        gap: var(--space-3);
        padding: var(--space-4) var(--space-5);
        background: var(--surface);
        border-radius: var(--radius-lg);
    }

    .changelog-content {
        font-size: var(--text-base);
        line-height: 1.7;
        color: var(--text);
    }

    .changelog-content :global(h2) {
        font-size: var(--text-lg);
        font-weight: 600;
        margin: 0 0 var(--space-2);
    }

    .changelog-content :global(h3) {
        font-size: var(--text-md);
        font-weight: 600;
        margin: var(--space-4) 0 var(--space-2);
    }

    .changelog-content :global(p) {
        margin: 0 0 var(--space-2);
    }

    .changelog-content :global(ul) {
        margin: 0 0 var(--space-3);
        padding-inline-start: var(--space-5);
    }

    .changelog-content :global(li) {
        margin-bottom: var(--space-1);
    }

    .changelog-content :global(code) {
        font-family: var(--font-mono, monospace);
        font-size: var(--text-sm);
    }

    .changelog-empty {
        font-size: var(--text-base);
        color: var(--text-muted);
        margin: 0;
    }
</style>
