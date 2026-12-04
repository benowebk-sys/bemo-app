<script lang="ts">
  import { onMount } from 'svelte';
  import { listProfilePosts, type ListedPost } from '$lib/api/bemo_ai';
  import { t } from '$lib/i18n';
  import {
    captionSnippet,
    chooseFilterFor,
    clearSelection,
    filterPosts,
    planSelectedDownloads,
    pruneSelection,
    selectAll,
    toggleSelected,
    visibleCount,
    type SelectedDownloadItem,
  } from '$lib/bemo_ai/choose-items';

  interface Props {
    url: string;
    contentType: string;
    cookiesFile: string;
    busy?: boolean;
    onDownload: (items: SelectedDownloadItem[]) => void;
    onClose: () => void;
  }

  let { url, contentType, cookiesFile, busy = false, onDownload, onClose }: Props = $props();

  let loading = $state(true);
  let loadFailed = $state(false);
  let posts = $state<ListedPost[]>([]);
  let selected = $state<Set<string>>(new Set());
  let pages = $state(1);

  let filter = $derived(chooseFilterFor(contentType));
  let filtered = $derived(filterPosts(posts, filter));
  let shown = $derived(filtered.slice(0, visibleCount(pages)));
  let selectedCount = $derived(filtered.filter((post) => selected.has(post.id)).length);
  let plan = $derived(planSelectedDownloads(posts, selected, filter));

  async function load() {
    loading = true;
    loadFailed = false;
    try {
      posts = await listProfilePosts(url, cookiesFile.trim() || null);
      selected = pruneSelection(selected, posts);
    } catch (error) {
      console.error('Failed to list profile posts:', error);
      loadFailed = true;
      posts = [];
    } finally {
      loading = false;
    }
  }

  function badgeFor(post: ListedPost): string {
    if (post.has_photo && post.has_video) return $t('bemo_ai.choose_items.mixed') as string;
    return post.has_video ? ($t('bemo_ai.choose_items.video') as string) : ($t('bemo_ai.choose_items.photo') as string);
  }

  onMount(load);
</script>

<section class="choose-items" aria-label={$t('bemo_ai.choose_items.title') as string}>
  <header class="choose-head">
    <div class="choose-title">
      <strong>{$t('bemo_ai.choose_items.title')}</strong>
      <span class="choose-hint">{$t('bemo_ai.choose_items.hint')}</span>
    </div>
    <button type="button" class="choose-link" onclick={onClose}>{$t('bemo_ai.choose_items.back')}</button>
  </header>

  <div class="choose-toolbar">
    <span class="choose-count" aria-live="polite">
      {$t('bemo_ai.choose_items.selected_count', { count: selectedCount })}
    </span>
    <div class="choose-actions">
      <button
        type="button"
        class="choose-action"
        disabled={loading || filtered.length === 0}
        onclick={() => (selected = new Set([...selected, ...selectAll(filtered)]))}
      >
        {$t('bemo_ai.choose_items.select_all')}
      </button>
      <button
        type="button"
        class="choose-action"
        disabled={selected.size === 0}
        onclick={() => (selected = clearSelection())}
      >
        {$t('bemo_ai.choose_items.clear')}
      </button>
      <button
        type="button"
        class="download-primary-btn choose-download"
        disabled={busy || plan.length === 0}
        onclick={() => onDownload(plan)}
      >
        {$t('bemo_ai.choose_items.download_selected', { count: selectedCount })}
      </button>
    </div>
  </div>

  {#if loading}
    <p class="choose-state">{$t('bemo_ai.choose_items.loading')}</p>
  {:else if loadFailed}
    <p class="choose-state choose-error" role="alert">{$t('bemo_ai.choose_items.load_failed')}</p>
    <button type="button" class="choose-action" onclick={load}>{$t('bemo_ai.choose_items.retry')}</button>
  {:else if filtered.length === 0}
    <p class="choose-state">{$t('bemo_ai.choose_items.empty')}</p>
  {:else}
    <ul class="choose-grid">
      {#each shown as post (post.id)}
        <li class="choose-card" class:is-selected={selected.has(post.id)}>
          <label class="choose-label">
            <span class="choose-thumb">
              {#if post.thumbnail}
                <img src={post.thumbnail} alt="" loading="lazy" referrerpolicy="no-referrer" />
              {/if}
              <span class="choose-badge">{badgeFor(post)}</span>
              <input
                type="checkbox"
                class="choose-check"
                checked={selected.has(post.id)}
                onchange={() => (selected = toggleSelected(selected, post.id))}
              />
            </span>
            <span class="choose-caption">
              {captionSnippet(post.caption) || $t('bemo_ai.choose_items.no_caption')}
            </span>
            {#if post.date}
              <span class="choose-date">{post.date.slice(0, 10)}</span>
            {/if}
          </label>
        </li>
      {/each}
    </ul>
    {#if shown.length < filtered.length}
      <button type="button" class="choose-more" onclick={() => (pages += 1)}>
        {$t('bemo_ai.choose_items.load_more')}
      </button>
    {/if}
  {/if}
</section>

<style>
  .choose-items {
    display: flex;
    flex-direction: column;
    gap: 12px;
    margin-block-start: 12px;
  }
  .choose-head,
  .choose-toolbar,
  .choose-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .choose-title {
    display: flex;
    flex-direction: column;
    text-align: start;
  }
  .choose-hint,
  .choose-count,
  .choose-date,
  .choose-state {
    font-size: 0.85rem;
    opacity: 0.75;
  }
  .choose-error {
    color: var(--color-danger, #c0392b);
    opacity: 1;
  }
  .choose-action,
  .choose-link,
  .choose-more {
    padding: 6px 12px;
    border-radius: 8px;
    border: 1px solid currentColor;
    background: transparent;
    cursor: pointer;
  }
  .choose-action:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .choose-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .choose-card {
    border-radius: 10px;
    overflow: hidden;
    outline: 2px solid transparent;
  }
  .choose-card.is-selected {
    outline-color: var(--color-accent, #2c7be5);
  }
  .choose-label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    cursor: pointer;
  }
  .choose-thumb {
    position: relative;
    display: block;
    aspect-ratio: 1 / 1;
    background: rgba(127, 127, 127, 0.18);
  }
  .choose-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .choose-badge {
    position: absolute;
    inset-block-end: 6px;
    inset-inline-start: 6px;
    padding: 2px 6px;
    border-radius: 6px;
    font-size: 0.72rem;
    background: rgba(0, 0, 0, 0.6);
    color: #fff;
  }
  .choose-check {
    position: absolute;
    inset-block-start: 6px;
    inset-inline-end: 6px;
    width: 18px;
    height: 18px;
  }
  .choose-caption {
    font-size: 0.8rem;
    text-align: start;
    overflow-wrap: anywhere;
  }
</style>
