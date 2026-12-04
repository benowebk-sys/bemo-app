<script lang="ts">
    import { t } from "$lib/i18n";
    import BemoBrand from "$components/brand/BemoBrand.svelte";
    import { getVersion } from "@tauri-apps/api/app";

    let version = $state("");

    $effect(() => {
        getVersion().then((v) => { version = v; }).catch(() => {});
    });

    const features = [
        "about.feature_download",
        "about.feature_tools",
        "about.feature_plugins",
        "about.feature_local",
        "about.feature_languages",
        "about.feature_tech",
    ] as const;
</script>

<div class="project-page">
    <section class="project-header">
        <span class="project-mark"><BemoBrand variant="mark" alt="" /></span>
        <p class="project-description">{$t("about.description")}</p>
    </section>

    <section class="surface-card project-card" aria-labelledby="project-features-title">
        <h2 id="project-features-title" class="project-card-title">{$t("about.features_title")}</h2>
        <ul class="project-features">
            {#each features as key}
                <li>{$t(key)}</li>
            {/each}
        </ul>
    </section>

    {#if version}
        <p class="project-version">
            {$t("about.version")} <span class="ltr-isolate" dir="ltr">{version}</span>
        </p>
    {/if}
</div>

<style>
    .project-page {
        display: flex;
        flex-direction: column;
        gap: var(--space-5);
    }

    .project-header {
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: var(--space-3);
        text-align: center;
    }

    .project-mark {
        display: inline-flex;
        pointer-events: none;
    }

    .project-description {
        font-size: var(--text-base);
        line-height: 1.8;
        color: var(--text-muted);
        max-width: 420px;
        margin: 0;
    }

    .project-card {
        display: flex;
        flex-direction: column;
        gap: var(--space-3);
        padding: var(--space-4) var(--space-5);
        background: var(--surface);
        border-radius: var(--radius-lg);
    }

    .project-card-title {
        font-size: var(--text-md);
        font-weight: 600;
        margin: 0;
    }

    .project-features {
        margin: 0;
        padding-inline-start: var(--space-5);
        display: flex;
        flex-direction: column;
        gap: var(--space-2);
        font-size: var(--text-base);
        line-height: 1.6;
        color: var(--text);
    }

    .project-version {
        font-size: var(--text-sm);
        font-weight: 500;
        color: var(--text-muted);
        text-align: center;
        margin: 0;
    }
</style>
