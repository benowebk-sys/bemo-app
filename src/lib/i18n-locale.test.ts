import { describe, it, expect, afterEach } from "vitest";
import { resolveSupportedLocale, detectSystemLocale, defaultLocale, SUPPORTED_LOCALES, isRtlLocale } from "./i18n";

describe("supported locales", () => {
  it("ships only English and Arabic", () => {
    expect([...SUPPORTED_LOCALES]).toEqual(["en", "ar"]);
    expect(defaultLocale).toBe("en");
  });

  it("marks only Arabic as right-to-left", () => {
    expect(isRtlLocale("ar")).toBe(true);
    expect(isRtlLocale("en")).toBe(false);
    expect(isRtlLocale("fa")).toBe(false);
  });
});

describe("resolveSupportedLocale", () => {
  it("resolves English regional tags to en", () => {
    expect(resolveSupportedLocale("en")).toBe("en");
    expect(resolveSupportedLocale("en-US")).toBe("en");
    expect(resolveSupportedLocale("en-GB")).toBe("en");
  });

  it("resolves Arabic regional tags to ar", () => {
    expect(resolveSupportedLocale("ar")).toBe("ar");
    expect(resolveSupportedLocale("ar-EG")).toBe("ar");
    expect(resolveSupportedLocale("ar-SA")).toBe("ar");
  });

  it("returns null for every other language, including ones that used to ship", () => {
    expect(resolveSupportedLocale(null)).toBeNull();
    expect(resolveSupportedLocale(undefined)).toBeNull();
    expect(resolveSupportedLocale("")).toBeNull();
    expect(resolveSupportedLocale("de-DE")).toBeNull();
    expect(resolveSupportedLocale("ko-KR")).toBeNull();
    expect(resolveSupportedLocale("zh-CN")).toBeNull();
    expect(resolveSupportedLocale("zh-TW")).toBeNull();
    expect(resolveSupportedLocale("pt-BR")).toBeNull();
    expect(resolveSupportedLocale("ru-RU")).toBeNull();
    expect(resolveSupportedLocale("fa-IR")).toBeNull();
  });
});

describe("detectSystemLocale", () => {
  const originalNavigator = globalThis.navigator;

  afterEach(() => {
    Object.defineProperty(globalThis, "navigator", {
      value: originalNavigator,
      configurable: true,
      writable: true,
    });
  });

  it("detects Arabic from navigator.languages", () => {
    Object.defineProperty(globalThis, "navigator", {
      value: { languages: ["ar-EG", "en-US"], language: "ar-EG" },
      configurable: true,
      writable: true,
    });
    expect(detectSystemLocale()).toBe("ar");
  });

  it("falls back to English when the system language is unsupported", () => {
    Object.defineProperty(globalThis, "navigator", {
      value: { languages: ["de-DE", "ko-KR"], language: "de-DE" },
      configurable: true,
      writable: true,
    });
    expect(detectSystemLocale()).toBe(defaultLocale);
  });

  it("falls back to English for Chinese, which is no longer shipped", () => {
    Object.defineProperty(globalThis, "navigator", {
      value: { languages: ["zh-CN", "en-US"], language: "zh-CN" },
      configurable: true,
      writable: true,
    });
    expect(detectSystemLocale()).toBe("en");
  });

  it("keeps English when the system language is English", () => {
    Object.defineProperty(globalThis, "navigator", {
      value: { languages: ["en-US"], language: "en-US" },
      configurable: true,
      writable: true,
    });
    expect(detectSystemLocale()).toBe(defaultLocale);
  });
});
