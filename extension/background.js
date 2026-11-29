/* global browser, WolfyAdblock, wolfy_adblock */
"use strict";

let engine = null;
let ready = false;
let blockedCount = 0;

async function initialize() {
  try {
    const wasm = await import(browser.runtime.getURL("wasm/wolfy_adblock.js"));
    await wasm.default();
    engine = new wasm.WolfyAdblock();

    const lists = ["filters/easylist.txt", "filters/easyprivacy.txt"];
    for (const path of lists) {
      try {
        const response = await fetch(browser.runtime.getURL(path));
        if (response.ok) engine.add_filter_list(await response.text());
      } catch (error) {
        console.warn("Wolfy Shield: unable to load filter list", path, error);
      }
    }
    ready = true;
    await browser.storage.local.set({ shieldReady: true });
  } catch (error) {
    ready = false;
    await browser.storage.local.set({ shieldReady: false, shieldError: String(error) });
    console.error("Wolfy Shield failed to initialize:", error);
  }
}

browser.webRequest.onBeforeRequest.addListener(
  (details) => {
    if (!ready || !engine) return {};
    const requestType = details.type === "main_frame" ? "document" : details.type;
    const blocked = engine.check_network_request(
      details.url,
      details.originUrl || details.documentUrl || "",
      requestType
    );
    if (blocked) {
      blockedCount += 1;
      browser.storage.local.set({ blockedCount }).catch(() => {});
      return { cancel: true };
    }
    return {};
  },
  { urls: ["<all_urls>"] },
  ["blocking"]
);

browser.runtime.onMessage.addListener((message) => {
  if (message && message.type === "wolfy-stats") {
    return Promise.resolve({
      ready,
      blockedCount,
      checkedCount: engine ? engine.checked_count() : 0
    });
  }
  return undefined;
});

initialize();
