// Search for ombryt's docs theme: loads the index (made by ombryt's [search] setting) on first use and ranks
// pages by where the words appear. No dependencies; for big sites, give the same index to MiniSearch or FlexSearch.
(() => {
  const input = document.getElementById("search");
  const box = document.getElementById("results");
  if (!input || !box) return;
  // No "/" key to press on a touch screen.
  if (matchMedia("(pointer: coarse)").matches) input.placeholder = input.placeholder.replace(" (press /)", "");
  let docs = null;
  // Tells screen readers how many results there are, instead of reading all of them at each key.
  const status = document.createElement("div");
  status.setAttribute("role", "status");
  status.setAttribute("aria-live", "polite");
  status.style.cssText = "position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap";
  box.after(status);

  // The site may be under a path (https://user.github.io/repo): the index has URLs from the site's own root.
  const base = new URL("..", document.currentScript.src).pathname.replace(/\/$/, "");

  // A project's own base.html may lack the attribute.
  const index = (document.currentScript.dataset.index || "/search.json").replace(/^\/?/, "/");

  const load = () => {
    if (!docs) docs = fetch(base + index).then((r) => r.json()).then((j) => j.documents);
    return docs;
  };
  const esc = (s) => s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
  const words = (q) => q.toLowerCase().split(/\s+/).filter((w) => w.length > 1);
  // One expression for all of the words, the longest first, with the match as a group for split().
  const re = (terms) => {
    const parts = terms.map((t) => t.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
    return new RegExp(`(${parts.sort((a, b) => b.length - a.length).join("|")})`, "gi");
  };

  const score = (doc, terms) => {
    let total = 0;
    const title = doc.title.toLowerCase();
    const heads = (doc.headings || []).map((h) => h.text.toLowerCase());
    const desc = (doc.description || "").toLowerCase();
    const text = (doc.text || "").toLowerCase();
    for (const t of terms) {
      let s = 0;
      if (title.includes(t)) s += 10;
      if (heads.some((h) => h.includes(t))) s += 5;
      if (desc.includes(t)) s += 3;
      if (text.includes(t)) s += 1 + Math.min(text.split(t).length - 2, 4) * 0.25;
      if (s === 0) return 0; // every word must be found somewhere
      total += s;
    }
    return total;
  };

  const snippet = (doc, terms) => {
    const body = doc.text || "";
    const term = terms.find((t) => body.toLowerCase().includes(t));
    const text = term ? body : doc.description || body;
    const i = term ? text.toLowerCase().indexOf(term) : 0;
    // About 160 characters around the word, cut between words where there is a space to cut at.
    const start = i > 60 ? Math.min(text.indexOf(" ", i - 60) + 1 || i, i) : 0;
    let end = start + 160;
    if (end < text.length) end = Math.max(text.lastIndexOf(" ", end), i + (term || "").length) || end;
    let s = text.slice(start, end);
    if (start > 0) s = "…" + s.replace(/^[\s.,:;·…]+/, "");
    if (end < text.length) s = s.replace(/[\s.,:;·…]+$/, "") + "…";
    // Every other part is a match.
    return s.split(re(terms)).map((part, n) => (n % 2 ? `<mark>${esc(part)}</mark>` : esc(part))).join("");
  };

  const anchor = (doc, terms) => {
    const h = (doc.headings || []).find((h) => terms.some((t) => h.text.toLowerCase().includes(t)));
    return base + (h && h.id ? `${doc.url}#${h.id}` : doc.url);
  };

  const run = async () => {
    const terms = words(input.value);
    if (!terms.length) {
      box.hidden = true;
      status.textContent = "";
      return;
    }
    const found = (await load())
      .map((d) => ({ d, s: score(d, terms) }))
      .filter((x) => x.s > 0)
      .sort((a, b) => b.s - a.s)
      .slice(0, 8);
    box.innerHTML = found.length
      ? found
          .map(({ d }) => `<a href="${anchor(d, terms)}"><strong>${esc(d.title)}</strong><span>${snippet(d, terms)}</span></a>`)
          .join("")
      : `<p>No pages match “${esc(input.value)}”.</p>`;
    box.hidden = false;
    status.textContent = found.length ? `${found.length} ${found.length === 1 ? "result" : "results"}` : "No results";
  };

  const close = () => {
    input.value = "";
    status.textContent = "";
    box.hidden = true;
    input.blur();
  };

  input.addEventListener("input", run);
  input.addEventListener("focus", load, { once: true });
  input.addEventListener("keydown", (e) => {
    if (e.key === "Escape") close();
    if (e.key === "Enter") box.querySelector("a")?.click();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "/" && document.activeElement !== input) {
      e.preventDefault();
      input.focus();
    }
  });
  // Close on a picked result, so the page is not kept with the results open (the back button would show them).
  box.addEventListener("click", (e) => {
    if (e.target.closest("a")) close();
  });
  // Pages restored from the back/forward cache keep their state; start them closed.
  window.addEventListener("pageshow", (e) => {
    if (e.persisted) close();
  });
  document.addEventListener("click", (e) => {
    if (!box.contains(e.target) && e.target !== input) box.hidden = true;
  });
})();
