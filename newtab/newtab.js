"use strict";

document.getElementById("search").addEventListener("submit", (event) => {
  event.preventDefault();
  const query = document.getElementById("q").value.trim();
  if (!query) return;
  const target = /^https?:\/\//i.test(query)
    ? query
    : "https://www.google.com/search?q=" + encodeURIComponent(query);
  window.location.assign(target);
});
