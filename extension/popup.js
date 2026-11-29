"use strict";

async function refresh() {
  const status = document.getElementById("status");
  const count = document.getElementById("count");
  try {
    const stats = await browser.runtime.sendMessage({ type: "wolfy-stats" });
    status.textContent = stats.ready ? "Protection active" : "Protection unavailable";
    count.textContent = String(stats.blockedCount);
    status.dataset.ready = String(stats.ready);
  } catch (error) {
    status.textContent = "Protection unavailable";
    count.textContent = "0";
  }
}

document.addEventListener("DOMContentLoaded", refresh);
