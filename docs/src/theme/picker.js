// The choice of theme on this site. Loaded in <head> without defer, so that a page is not shown in the docs theme before
// the chosen one. The choice is remembered in this browser; ?theme=<name> shows a page in a theme without changing it.
// The stylesheets are made by docs/themes.sh.
{
  const script = document.currentScript;
  const names = script.dataset.themes.split(","); // this site's own first
  const href = (name) => new URL(`picker/${name}.css`, script.src).href;
  const known = (name) => (names.includes(name) ? name : null);
  const saved = () => {
    try {
      return known(localStorage.getItem("theme"));
    } catch {
      return null; // storage can be turned off
    }
  };
  let current = known(new URLSearchParams(location.search).get("theme")) || saved() || names[0];
  const own = (on) => {
    for (const link of document.querySelectorAll("link[href$='/css/highlight.css']")) link.media = on ? "all" : "not all";
  };
  if (current !== names[0]) {
    // Written, not added: the page waits for a stylesheet that is in its source.
    document.write(`<link rel="stylesheet" href="${href(current)}" data-picked-theme>`);
    own(false);
  }

  const show = (name) => {
    current = name;
    const old = document.querySelectorAll("link[data-picked-theme]");
    const swap = () => {
      if (current !== name) return; // another was chosen while this one loaded
      own(name === names[0]);
      for (const link of old) link.remove();
    };
    if (name === names[0]) return swap();
    const link = document.createElement("link");
    link.rel = "stylesheet";
    link.href = href(name);
    link.dataset.pickedTheme = "";
    link.onload = swap;
    script.after(link);
  };

  addEventListener("DOMContentLoaded", () => {
    const select = document.getElementById("theme-picker");
    const pick = (name) => {
      if (select) select.value = name;
      try {
        localStorage.setItem("theme", name);
      } catch {}
      show(name);
    };
    if (select) {
      select.value = current;
      select.hidden = false;
      select.addEventListener("change", () => {
        if (known(select.value)) return pick(select.value);
        // A theme with templates of its own is a site of its own. The menu keeps this one, for the way back.
        const name = select.value;
        select.value = current;
        location.href = `/examples/${name}/`;
      });
    }
    // Buttons in a page can choose one too: <button data-pick-theme="book">.
    addEventListener("click", (event) => {
      const button = event.target.closest?.("[data-pick-theme]");
      if (button && known(button.dataset.pickTheme)) pick(button.dataset.pickTheme);
    });
  });
}
