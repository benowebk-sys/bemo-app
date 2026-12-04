import { describe, expect, it } from 'vitest';
import type { ListedPost } from '$lib/api/bemo_ai';
import {
  PAGE_SIZE,
  captionSnippet,
  chooseFilterFor,
  clearSelection,
  filterPosts,
  planSelectedDownloads,
  pruneSelection,
  selectAll,
  toggleSelected,
  visibleCount,
} from './choose-items';

function post(id: string, over: Partial<ListedPost> = {}): ListedPost {
  return {
    id,
    permalink: `https://www.instagram.com/p/${id}/`,
    caption: '',
    date: null,
    thumbnail: null,
    media_count: 1,
    has_photo: true,
    has_video: false,
    ...over,
  };
}

const photo = post('a');
const video = post('b', { has_photo: false, has_video: true });
const mixed = post('c', { has_video: true, media_count: 2 });
const all = [photo, video, mixed];

describe('choose items filters', () => {
  it('maps category tabs to grid filters', () => {
    expect(chooseFilterFor('all')).toBe('all');
    expect(chooseFilterFor('photos')).toBe('photos');
    expect(chooseFilterFor('videos')).toBe('videos');
    expect(chooseFilterFor('stories')).toBe('all');
  });

  it('shows only matching posts on the Videos and Photos tabs', () => {
    expect(filterPosts(all, 'all').map((p) => p.id)).toEqual(['a', 'b', 'c']);
    expect(filterPosts(all, 'videos').map((p) => p.id)).toEqual(['b', 'c']);
    expect(filterPosts(all, 'photos').map((p) => p.id)).toEqual(['a', 'c']);
  });
});

describe('choose items paging and captions', () => {
  it('grows by one page per load more press', () => {
    expect(visibleCount(1)).toBe(PAGE_SIZE);
    expect(visibleCount(3)).toBe(PAGE_SIZE * 3);
    expect(visibleCount(0)).toBe(PAGE_SIZE);
  });

  it('shortens captions to one line', () => {
    expect(captionSnippet('  hello\n\n  world ')).toBe('hello world');
    const long = 'x'.repeat(200);
    const snippet = captionSnippet(long, 20);
    expect(snippet.length).toBe(20);
    expect(snippet.endsWith('…')).toBe(true);
  });
});

describe('choose items selection', () => {
  it('toggles, selects all and clears without changing the input set', () => {
    const start = new Set<string>();
    const one = toggleSelected(start, 'a');
    expect([...one]).toEqual(['a']);
    expect(start.size).toBe(0);
    expect([...toggleSelected(one, 'a')]).toEqual([]);
    expect([...selectAll(all)]).toEqual(['a', 'b', 'c']);
    expect(clearSelection().size).toBe(0);
  });

  it('drops selections that are no longer listed', () => {
    const selected = new Set(['a', 'zzz']);
    expect([...pruneSelection(selected, all)]).toEqual(['a']);
  });
});

describe('planSelectedDownloads', () => {
  it('downloads only selected posts, in list order', () => {
    const items = planSelectedDownloads(all, new Set(['b', 'a']), 'all');
    expect(items).toEqual([
      { url: photo.permalink, contentType: 'photos' },
      { url: video.permalink, contentType: 'videos' },
    ]);
  });

  it('fetches both types for a mixed post on the All tab', () => {
    const items = planSelectedDownloads(all, new Set(['c']), 'all');
    expect(items).toEqual([
      { url: mixed.permalink, contentType: 'photos' },
      { url: mixed.permalink, contentType: 'videos' },
    ]);
  });

  it('respects the Videos and Photos tabs', () => {
    const selected = new Set(['a', 'b', 'c']);
    expect(planSelectedDownloads(all, selected, 'videos')).toEqual([
      { url: video.permalink, contentType: 'videos' },
      { url: mixed.permalink, contentType: 'videos' },
    ]);
    expect(planSelectedDownloads(all, selected, 'photos')).toEqual([
      { url: photo.permalink, contentType: 'photos' },
      { url: mixed.permalink, contentType: 'photos' },
    ]);
  });

  it('returns nothing when nothing is selected', () => {
    expect(planSelectedDownloads(all, new Set(), 'all')).toEqual([]);
  });
});
