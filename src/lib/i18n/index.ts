import i18n from "sveltekit-i18n";
import en from "./en.json";

type Payload = [payload?: Record<string, unknown>];

// The app ships exactly two languages: English (default, embedded in the main
// bundle so the UI is never empty) and Arabic (RTL).
const config = {
  initLocale: "en",
  fallbackLocale: "en",
  translations: { en },
  loaders: [
    {
      locale: "en",
      key: "",
      loader: async () => (await import("./en.json")).default,
    },
    {
      locale: "ar",
      key: "",
      loader: async () => (await import("./ar.json")).default,
    },
  ],
};

export const defaultLocale = "en";

export const SUPPORTED_LOCALES = ["en", "ar"] as const;

export function resolveSupportedLocale(lang: string | null | undefined): string | null {
  if (!lang) return null;
  const prefix2 = lang.trim().toLowerCase().slice(0, 2);
  const found = SUPPORTED_LOCALES.find((l) => l === prefix2);
  return found ?? null;
}

export function detectSystemLocale(): string {
  if (typeof navigator !== "undefined") {
    if (Array.isArray(navigator.languages)) {
      for (const candidate of navigator.languages) {
        const resolved = resolveSupportedLocale(candidate);
        if (resolved) return resolved;
      }
    }
    if (typeof navigator.language === "string") {
      const resolved = resolveSupportedLocale(navigator.language);
      if (resolved) return resolved;
    }
  }
  return defaultLocale;
}

export const RTL_LOCALES = ["ar"];

export function isRtlLocale(l: string | null | undefined): boolean {
  return !!l && RTL_LOCALES.includes(l);
}

export const { t, locale, locales, loading, loadTranslations } = new i18n<Payload>(config);
