<script lang="ts">
    import { t } from "$lib/i18n";
    import { getVersion } from "@tauri-apps/api/app";
    import { BUILD_INFO } from "$lib/build-info";

    let version = $state("");

    $effect(() => {
        getVersion().then(v => { version = v; }).catch(() => {});
    });

    const buildDetails = $derived(
        [BUILD_INFO.commitShort, BUILD_INFO.branch, BUILD_INFO.date]
            .filter((part) => part && part !== "unknown")
            .join(" · ")
    );

    const cards = [
        { href: "/about/terms", titleKey: "about.card_terms_title", descKey: "about.card_terms_desc" },
    ] as const;

</script>

<div class="about-overview">
    <header class="about-hero">
        <img src="/icons/about-64.png" alt="" class="about-app-icon" width="64" height="64" draggable="false" />
        <div class="about-identity">
            <div class="about-name-row">
                <h1>Bemo Downloader</h1>
                {#if version}
                    <span class="tag about-version">{$t("about.version")} {version}</span>
                {/if}
            </div>
            <p class="about-tagline">{$t("about.tagline")}</p>
            <p class="about-desc">{$t("about.description")}</p>
            <span class="about-build">com.belalmohamed.bemodownloader</span>
            {#if buildDetails}
                <span class="about-build">{buildDetails}</span>
            {/if}
        </div>
    </header>

    <div class="about-cards">
        {#each cards as card}
            <a href={card.href} class="surface-card interactive about-card">
                <span class="list-row">
                    <span class="list-row-content">
                        <span class="list-row-title">{$t(card.titleKey)}</span>
                        <span class="list-row-sub about-card-desc">{$t(card.descKey)}</span>
                    </span>
                    <span class="list-row-trailing about-card-chevron" aria-hidden="true">›</span>
                </span>
            </a>
        {/each}
    </div>

    <section class="about-developer">
        <dl class="about-developer-list">
            <dt>{$t("about.developer_label")}</dt>
            <dd>Belal Mohamed</dd>
            <dt>{$t("about.email_label")}</dt>
            <dd><a href="mailto:belalmohamedyousry@gmail.com">belalmohamedyousry@gmail.com</a></dd>
        </dl>
    </section>

    <section class="about-notices" aria-labelledby="about-notices-title">
        <h2 id="about-notices-title" class="about-notices-title">Third-party notices</h2>
        <ul class="about-notices-list">
            <li><span>grammers</span><span class="about-notice-license">MIT or Apache-2.0</span></li>
            <li><span>Noto Serif Lao</span><span class="about-notice-license">SIL Open Font License 1.1</span></li>
            <li><span>cat-catch</span><span class="about-notice-license">MIT</span></li>
        </ul>
    </section>

</div>

<style>
    .about-overview {
        display: flex;
        flex-direction: column;
        gap: var(--space-6);
    }

    .about-hero {
        display: flex;
        align-items: flex-start;
        gap: var(--space-5);
        padding: var(--space-2) 0;
    }

    .about-app-icon {
        width: 72px;
        height: 72px;
        border-radius: 17px;
        object-fit: cover;
        box-shadow: 0 8px 20px rgba(var(--shadow-ink), var(--elev-alpha-2)), 0 0 0 var(--hairline) var(--content-border);
        flex-shrink: 0;
    }

    .about-identity {
        display: flex;
        flex-direction: column;
        gap: var(--space-2);
        min-width: 0;
    }

    .about-name-row {
        display: flex;
        align-items: center;
        gap: var(--space-3);
        flex-wrap: wrap;
    }

    .about-identity h1 {
        font-family: var(--font-display);
        font-size: var(--text-2xl);
        line-height: var(--leading-2xl);
        font-weight: 700;
        letter-spacing: var(--track-tight);
        margin: 0;
    }

    .about-tagline {
        font-size: var(--text-md);
        line-height: var(--leading-md);
        color: var(--text-muted);
        margin: 0;
    }

    .about-desc {
        font-size: var(--text-base);
        line-height: var(--leading-base);
        color: var(--text-muted);
        margin: 0;
        max-width: 60ch;
    }

    .about-build {
        font-family: var(--font-mono);
        font-size: var(--text-xs);
        color: var(--text-dim);
        user-select: all;
    }

    .about-developer {
        display: flex;
        flex-direction: column;
        gap: var(--space-3);
        padding: var(--space-4) var(--space-5);
        background: var(--surface);
        border-radius: var(--radius-lg);
        box-shadow: inset 0 0 0 var(--hairline) var(--content-border);
    }

    .about-developer-list {
        display: grid;
        grid-template-columns: max-content 1fr;
        gap: var(--space-2) var(--space-4);
        margin: 0;
        font-size: var(--text-base);
    }

    .about-developer-list dt {
        color: var(--text-dim);
    }

    .about-developer-list dd {
        margin: 0;
        overflow-wrap: anywhere;
    }

    .about-notices {
        display: flex;
        flex-direction: column;
        gap: var(--space-3);
        padding: var(--space-4) var(--space-5);
        background: var(--surface);
        border-radius: var(--radius-lg);
        box-shadow: inset 0 0 0 var(--hairline) var(--content-border);
    }

    .about-notices-title {
        font-size: var(--text-base);
        font-weight: 600;
        margin: 0;
        color: var(--text-muted);
    }

    .about-notices-list {
        list-style: none;
        margin: 0;
        padding: 0;
        display: flex;
        flex-direction: column;
        gap: var(--space-2);
        font-size: var(--text-sm);
    }

    .about-notices-list li {
        display: flex;
        justify-content: space-between;
        gap: var(--space-4);
        flex-wrap: wrap;
    }

    .about-notice-license {
        color: var(--text-dim);
    }

    .about-cards {
        display: flex;
        flex-direction: column;
        gap: 0;
        background: var(--surface);
        border-radius: var(--radius-lg);
        box-shadow: inset 0 0 0 var(--hairline) var(--content-border);
        overflow: hidden;
    }

    .about-card {
        display: block;
        text-decoration: none;
        color: inherit;
        border-radius: 0;
        box-shadow: none;
        position: relative;
    }

    .about-card + .about-card::before {
        content: "";
        position: absolute;
        top: 0;
        left: var(--space-4);
        right: 0;
        height: var(--hairline);
        background: var(--separator);
    }

    .about-card .list-row {
        padding: var(--space-3) var(--space-4);
        border-radius: 0;
    }

    .about-card-desc {
        white-space: normal;
    }

    .about-card-chevron {
        font-size: var(--text-lg);
        line-height: 1;
    }

    @media (max-width: 520px) {
        .about-hero {
            flex-direction: column;
            align-items: center;
            text-align: center;
        }

        .about-name-row {
            justify-content: center;
        }
    }
</style>
