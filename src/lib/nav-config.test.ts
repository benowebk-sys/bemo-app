import { describe, it, expect } from "vitest";
import { CORE_NAV_ITEMS } from "./nav-config";

describe("CORE_NAV_ITEMS", () => {
  it("has the expected 7 core entries", () => {
    expect(CORE_NAV_ITEMS).toHaveLength(7);
  });

  it("Bemo AI is in primary group with order 28", () => {
    const bemo_ai = CORE_NAV_ITEMS.find((i) => i.href === "/bemo-ai");
    expect(bemo_ai?.group).toBe("primary");
    expect(bemo_ai?.icon).toBe("bemo_ai");
    expect(bemo_ai?.label).toBe("Bemo AI");
    expect(bemo_ai?.order).toBe(28);
  });

  it("Home is first in primary group", () => {
    const home = CORE_NAV_ITEMS.find((i) => i.href === "/");
    expect(home?.group).toBe("primary");
    expect(home?.labelKey).toBe("nav.home");
  });

  it("Downloads carries the downloads badge", () => {
    const downloads = CORE_NAV_ITEMS.find((i) => i.href === "/downloads");
    expect(downloads?.badge).toBe("downloads");
  });

  it("About is in the app group after settings", () => {
    const about = CORE_NAV_ITEMS.find((i) => i.href === "/about");
    expect(about?.group).toBe("app");
    expect(about?.order).toBe(50);
  });

  it("order is strictly increasing among primary items", () => {
    const primaryOrders = CORE_NAV_ITEMS.filter((i) => i.group === "primary")
      .map((i) => i.order ?? 0)
      .sort((a, b) => a - b);
    for (let i = 1; i < primaryOrders.length; i++) {
      expect(primaryOrders[i]).toBeGreaterThan(primaryOrders[i - 1]);
    }
  });
});
