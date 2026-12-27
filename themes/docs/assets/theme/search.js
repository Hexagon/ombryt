// Search for ombryt's docs theme: loads the index (made by ombryt's [search] setting) on first use and ranks
// pages by where the words appear. No dependencies; for big sites, give the same index to MiniSearch or FlexSearch.
(() => {
  // The names without _ are those of a base.html from before 0.9 that a site has a copy of.
  const input = document.querySelector("#_search, input#search");
  const box = document.querySelector("#_results, div#results");
  if (!input || !box) return;
  // No "/" key to press on a touch screen.
  if (matchMedia("(pointer: coarse)").matches) input.placeholder = input.placeholder.replace(" (press /)", "");
  let docs = null;
  // How many results are shown, and which one the arrow keys have chosen (none: -1).
  let shown = 8;
  let chosen = -1;
  // For screen readers the field is a combobox and the results are its list.
  for (const [name, value] of [["role", "combobox"], ["aria-autocomplete", "list"], ["aria-expanded", "false"], ["aria-controls", "_results-list"]])
    input.setAttribute(name, value);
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

  const open = (yes) => {
    box.hidden = !yes;
    input.setAttribute("aria-expanded", String(yes));
  };

  // Marks result n as the chosen one, for the eye and for screen readers. -1 is none.
  const choose = (n) => {
    const options = [...box.querySelectorAll("a")];
    chosen = options.length ? (n + options.length + 1) % (options.length + 1) : -1;
    if (chosen === options.length) chosen = -1;
    options.forEach((a, i) => a.setAttribute("aria-selected", String(i === chosen)));
    if (chosen < 0) return input.removeAttribute("aria-activedescendant");
    input.setAttribute("aria-activedescendant", options[chosen].id);
    options[chosen].scrollIntoView({ block: "nearest" });
  };

  const run = async () => {
    const terms = words(input.value);
    if (!terms.length) {
      open(false);
      status.textContent = "";
      return;
    }
    const found = (await load())
      .map((d) => ({ d, s: score(d, terms) }))
      .filter((x) => x.s > 0)
      .sort((a, b) => b.s - a.s);
    const list = found
      .slice(0, shown)
      .map(({ d }, n) => `<a href="${anchor(d, terms)}" id="_result-${n}" role="option"><strong>${esc(d.title)}</strong><span>${snippet(d, terms)}</span></a>`)
      .join("");
    const more = found.length > shown ? `<button type="button">Show more (${found.length - shown})</button>` : "";
    box.innerHTML = found.length
      ? `<div id="_results-list" role="listbox" aria-label="Search results">${list}</div>${more}`
      : `<p>No pages match “${esc(input.value)}”.</p>`;
    open(true);
    choose(chosen < found.length ? chosen : -1);
    const count = `${found.length} ${found.length === 1 ? "result" : "results"}`;
    status.textContent = found.length ? count + (more ? `, ${shown} shown` : "") : "No results";
  };

  const close = () => {
    input.value = "";
    status.textContent = "";
    open(false);
    choose(-1);
    input.blur();
  };

  input.addEventListener("input", () => {
    shown = 8;
    chosen = -1;
    run();
  });
  input.addEventListener("focus", load, { once: true });
  input.addEventListener("keydown", (e) => {
    if (e.key === "Escape") close();
    // Enter opens the chosen result, or the first.
    if (e.key === "Enter") (box.querySelector('[aria-selected="true"]') || box.querySelector("a"))?.click();
    if ((e.key === "ArrowDown" || e.key === "ArrowUp") && !box.hidden) {
      e.preventDefault();
      choose(chosen + (e.key === "ArrowDown" ? 1 : -1));
    }
  });
  document.addEventListener("keydown", (e) => {
    const k = e.key.toLowerCase() === "k" && (e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey;
    if ((e.key === "/" || k) && document.activeElement !== input) {
      // "/" is a character to type in another field.
      if (!k && document.activeElement?.matches?.("input, textarea, select, [contenteditable]")) return;
      e.preventDefault();
      input.focus();
      input.select();
    }
  });
  // Close on a picked result, so the page is not kept with the results open (the back button would show them).
  box.addEventListener("click", (e) => {
    if (e.target.closest("a")) close();
    if (e.target.closest("button")) {
      shown += 8;
      run().then(() => input.focus());
    }
  });
  // Pages restored from the back/forward cache keep their state; start them closed.
  window.addEventListener("pageshow", (e) => {
    if (e.persisted) close();
  });
  document.addEventListener("click", (e) => {
    if (!box.contains(e.target) && e.target !== input) box.hidden = true;
  });
})();
