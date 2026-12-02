import test from "node:test";
import assert from "node:assert/strict";

import { buildBemoSchemeUrl, openBemoScheme } from "../src/send-via-scheme.js";

test("buildBemoSchemeUrl strips https prefix and preserves http protocol in bemo-downloader://", () => {
  assert.equal(
    buildBemoSchemeUrl("https://www.youtube.com/watch?v=abc"),
    "bemo-downloader://www.youtube.com/watch?v=abc"
  );
  assert.equal(
    buildBemoSchemeUrl("http://example.com/v"),
    "bemo-downloader://http://example.com/v"
  );
});

test("buildBemoSchemeUrl preserves an already-bemo-downloader URL", () => {
  assert.equal(
    buildBemoSchemeUrl("bemo-downloader://example.com/v"),
    "bemo-downloader://example.com/v"
  );
});

test("buildBemoSchemeUrl wraps magnet/p2p URLs without an extra slash", () => {
  assert.equal(
    buildBemoSchemeUrl("magnet:?xt=urn:btih:abc"),
    "bemo-downloader:magnet:?xt=urn:btih:abc"
  );
  assert.equal(
    buildBemoSchemeUrl("p2p:foo"),
    "bemo-downloader:p2p:foo"
  );
});

test("buildBemoSchemeUrl returns null for empty / non-string input", () => {
  assert.equal(buildBemoSchemeUrl(""), null);
  assert.equal(buildBemoSchemeUrl("   "), null);
  assert.equal(buildBemoSchemeUrl(null), null);
  assert.equal(buildBemoSchemeUrl(undefined), null);
  assert.equal(buildBemoSchemeUrl(42), null);
});

test("openBemoScheme creates a hidden tab and schedules its removal", async () => {
  const events = [];
  const scheduled = [];

  const tabs = {
    create: async (options) => {
      events.push(["create", options]);
      return { id: 1234 };
    },
    remove: (id) => {
      events.push(["remove", id]);
      return Promise.resolve();
    },
  };

  const schedule = (fn, ms) => {
    scheduled.push({ fn, ms });
    return null;
  };

  const result = await openBemoScheme("https://example.com/v", {
    tabs,
    schedule,
    tabLifetimeMs: 500,
  });

  assert.deepEqual(result, { ok: true, schemeUrl: "bemo-downloader://example.com/v" });
  assert.deepEqual(events, [
    ["create", { url: "bemo-downloader://example.com/v", active: false }],
  ]);
  assert.equal(scheduled.length, 1);
  assert.equal(scheduled[0].ms, 500);

  // Run the scheduled cleanup: the throwaway tab should be removed.
  scheduled[0].fn();
  assert.deepEqual(events[1], ["remove", 1234]);
});

test("openBemoScheme does not navigate the user's active tab", async () => {
  let updateCalled = false;
  const tabs = {
    create: async () => ({ id: 99 }),
    update: async () => {
      updateCalled = true;
    },
    remove: () => Promise.resolve(),
  };

  const result = await openBemoScheme("https://example.com/v", {
    tabs,
    schedule: () => {},
  });

  assert.equal(result.ok, true);
  assert.equal(updateCalled, false);
});

test("openBemoScheme returns invalid-url for empty input", async () => {
  const result = await openBemoScheme("", {
    tabs: { create: async () => ({ id: 1 }), remove: () => Promise.resolve() },
    schedule: () => {},
  });
  assert.deepEqual(result, { ok: false, reason: "invalid-url" });
});

test("openBemoScheme returns tabs-api-unavailable when tabs.create is missing", async () => {
  const result = await openBemoScheme("https://example.com/v", {
    tabs: {},
    schedule: () => {},
  });
  assert.deepEqual(result, { ok: false, reason: "tabs-api-unavailable" });
});

test("openBemoScheme reports tabs-create-failed when tabs.create throws", async () => {
  const tabs = {
    create: async () => {
      throw new Error("permission denied");
    },
    remove: () => Promise.resolve(),
  };

  const result = await openBemoScheme("https://example.com/v", {
    tabs,
    schedule: () => {},
  });

  assert.deepEqual(result, {
    ok: false,
    reason: "tabs-create-failed",
    message: "permission denied",
  });
});

test("openBemoScheme tolerates a sync remove() that throws", async () => {
  const tabs = {
    create: async () => ({ id: 7 }),
    remove: () => {
      throw new Error("tab is gone");
    },
  };

  const calls = [];
  const schedule = (fn) => {
    calls.push(fn);
  };

  const result = await openBemoScheme("https://example.com/v", {
    tabs,
    schedule,
  });

  assert.equal(result.ok, true);
  assert.doesNotThrow(() => calls[0]());
});
