import type { ListedPost } from '$lib/api/bemo_ai';

export const PAGE_SIZE = 24;
export const CAPTION_SNIPPET_LENGTH = 80;

export type ChooseFilter = 'all' | 'photos' | 'videos';

export interface SelectedDownloadItem {
  url: string;
  contentType: 'photos' | 'videos';
}

/** Maps the category tab to the filter used by the post grid. */
export function chooseFilterFor(contentType: string): ChooseFilter {
  if (contentType === 'photos') return 'photos';
  if (contentType === 'videos') return 'videos';
  return 'all';
}

/** Posts that match the category tab, in the order the engine listed them. */
export function filterPosts(posts: ListedPost[], filter: ChooseFilter): ListedPost[] {
  if (filter === 'photos') return posts.filter((post) => post.has_photo);
  if (filter === 'videos') return posts.filter((post) => post.has_video);
  return posts;
}

/** Number of grid cards to show after the given number of "load more" presses. */
export function visibleCount(pages: number): number {
  return Math.max(1, pages) * PAGE_SIZE;
}

/** Collapses whitespace and shortens the caption to one line for the card. */
export function captionSnippet(caption: string, max = CAPTION_SNIPPET_LENGTH): string {
  const oneLine = caption.replace(/\s+/g, ' ').trim();
  if (oneLine.length <= max) return oneLine;
  return `${oneLine.slice(0, Math.max(0, max - 1)).trimEnd()}…`;
}

export function toggleSelected(selected: ReadonlySet<string>, id: string): Set<string> {
  const next = new Set(selected);
  if (next.has(id)) next.delete(id);
  else next.add(id);
  return next;
}

export function selectAll(posts: ListedPost[]): Set<string> {
  return new Set(posts.map((post) => post.id));
}

export function clearSelection(): Set<string> {
  return new Set();
}

/** Keeps only selections that still exist in the loaded list. */
export function pruneSelection(selected: ReadonlySet<string>, posts: ListedPost[]): Set<string> {
  const ids = new Set(posts.map((post) => post.id));
  return new Set([...selected].filter((id) => ids.has(id)));
}

/**
 * Turns the selected posts into the downloads to run, in list order.
 * A post with both photos and videos is fetched once per type, so the
 * "Videos" tab only fetches videos and the "Photos" tab only photos.
 */
export function planSelectedDownloads(
  posts: ListedPost[],
  selected: ReadonlySet<string>,
  filter: ChooseFilter,
): SelectedDownloadItem[] {
  const items: SelectedDownloadItem[] = [];
  for (const post of posts) {
    if (!selected.has(post.id)) continue;
    if (filter !== 'videos' && post.has_photo) {
      items.push({ url: post.permalink, contentType: 'photos' });
    }
    if (filter !== 'photos' && post.has_video) {
      items.push({ url: post.permalink, contentType: 'videos' });
    }
  }
  return items;
}
