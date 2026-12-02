import { describe, it, expect } from "vitest";
import en from "./i18n/en.json";
import ar from "./i18n/ar.json";

type Json = { [key: string]: Json | string };

function flatten(obj: Json, prefix = "", out: Record<string, string> = {}): Record<string, string> {
  for (const [key, value] of Object.entries(obj)) {
    const path = prefix ? `${prefix}.${key}` : key;
    if (typeof value === "string") out[path] = value;
    else flatten(value, path, out);
  }
  return out;
}

const PLACEHOLDER = /\{\{?\s*[A-Za-z_][A-Za-z0-9_]*\s*\}?\}/g;

function placeholders(value: string): string[] {
  return [...value.matchAll(PLACEHOLDER)].map((m) => m[0].replace(/\s/g, "")).sort();
}

const enFlat = flatten(en as Json);
const arFlat = flatten(ar as Json);

describe("ar.json parity with en.json", () => {
  it("has every English leaf key", () => {
    const missing = Object.keys(enFlat).filter((k) => !(k in arFlat));
    expect(missing).toEqual([]);
  });

  it("has no keys that English does not have", () => {
    const extra = Object.keys(arFlat).filter((k) => !(k in enFlat));
    expect(extra).toEqual([]);
  });

  it("has no empty values", () => {
    const empty = Object.keys(arFlat).filter((k) => arFlat[k].trim() === "");
    expect(empty).toEqual([]);
  });

  it("keeps the same placeholder set for every key", () => {
    const mismatched = Object.keys(enFlat).filter(
      (k) => k in arFlat && placeholders(enFlat[k]).join("|") !== placeholders(arFlat[k]).join("|"),
    );
    expect(mismatched).toEqual([]);
  });
});
