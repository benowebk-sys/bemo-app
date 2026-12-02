/**
 * The Bemo AI download engine reports stage names and status messages in
 * English from the Rust side. This module maps the known ones onto the active
 * locale and passes everything else through untouched.
 */

export type BemoAiTranslate = (key: string, values?: Record<string, unknown>) => string;

const STAGE_KEYS: Record<string, string> = {
  setup: 'bemo_ai.stage_setup',
  photos: 'bemo_ai.stage_photos',
  videos: 'bemo_ai.stage_videos',
  stories: 'bemo_ai.stage_stories',
  highlights: 'bemo_ai.stage_highlights'
};

const STATUS_KEYS: Record<string, string> = {
  'Download cancelled': 'bemo_ai.status_cancelled',
  'Provisioning download engine binary...': 'bemo_ai.status_provisioning',
  'Switching to secondary video engine (yt-dlp)...': 'bemo_ai.status_switching_engine',
  'Engine not found (auto-download available)': 'bemo_ai.engine_missing',
  'All download engines ready': 'bemo_ai.engines_ready'
};

export function bemoAiStageLabel(
  stage: string | null | undefined,
  t: BemoAiTranslate
): string {
  if (!stage) return '';
  const key = STAGE_KEYS[stage.trim().toLowerCase()];
  return key ? t(key) : stage;
}

export function bemoAiStatusMessage(
  message: string | null | undefined,
  t: BemoAiTranslate
): string {
  if (!message) return '';
  const text = message.trim();

  const exact = STATUS_KEYS[text];
  if (exact) return t(exact);

  if (text.startsWith('Starting ')) {
    return t('bemo_ai.status_starting', {
      stage: bemoAiStageLabel(text.slice('Starting '.length), t)
    });
  }
  if (text.startsWith('Downloaded: ')) {
    return t('bemo_ai.status_downloaded', { file: text.slice('Downloaded: '.length) });
  }
  const success = /^Successfully downloaded (\d+) files$/.exec(text);
  if (success) {
    return t('bemo_ai.status_success', { count: success[1] });
  }

  return text;
}
