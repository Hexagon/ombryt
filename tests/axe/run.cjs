// Runs axe on every page of a built site: node run.cjs <site directory> <axe.min.js>. See run.sh.
const fs = require("node:fs");
const http = require("node:http");
const path = require("node:path");
const { chromium } = require("playwright");

const [site, axe] = process.argv.slice(2);
const types = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".svg": "image/svg+xml", ".json": "application/json" };
const pages = fs.readdirSync(site, { recursive: true }).map((f) => f.replaceAll(path.sep, "/"));
const queue = [];
for (const file of pages.filter((f) => f.endsWith(".html")).sort()) {
  // The pages of `aliases` only send the reader on.
  if (/http-equiv="?refresh/i.test(fs.readFileSync(path.join(site, file), "utf8"))) continue;
  for (const colorScheme of ["light", "dark"]) for (const width of [1300, 390]) queue.push({ file, colorScheme, width });
}

const server = http.createServer((request, response) => {
  const file = path.join(site, decodeURIComponent(new URL(request.url, "http://localhost").pathname));
  fs.readFile(file.endsWith(path.sep) ? path.join(file, "index.html") : file, (error, body) => {
    response.writeHead(error ? 404 : 200, { "content-type": types[path.extname(file) || ".html"] || "application/octet-stream" });
    response.end(error ? "" : body);
  });
});

const found = new Map();
async function check(browser, origin) {
  for (let job; (job = queue.shift()); ) {
    const { file, colorScheme, width } = job;
    const page = await browser.newPage({ colorScheme, viewport: { width, height: 900 }, reducedMotion: "reduce" });
    // Nothing from other hosts, such as a script that counts visits.
    await page.route((url) => url.origin !== origin, (route) => route.abort());
    await page.goto(`${origin}/${file}`);
    const menu = page.locator(".menu-button");
    if (await menu.isVisible()) await menu.click();
    await page.addScriptTag({ path: axe });
    // A markdown table has a header row also when a column needs no name.
    const { violations } = await page.evaluate(() => axe.run({ rules: { "empty-table-header": { enabled: false } } }));
    for (const { id, impact, nodes } of violations) {
      for (const node of nodes) {
        const why = [...node.any, ...node.all, ...node.none].map((c) => c.message)[0] || "";
        const line = `${impact} ${id}: ${node.html.slice(0, 120)}\n    ${why}`;
        const where = found.get(line) || [];
        where.push(`${file} (${colorScheme}, ${width})`);
        found.set(line, where);
      }
    }
    await page.close();
  }
}

server.listen(0, "127.0.0.1", async () => {
  const origin = `http://127.0.0.1:${server.address().port}`;
  const count = queue.length;
  const browser = await chromium.launch();
  await Promise.all([1, 2, 3, 4].map(() => check(browser, origin)));
  await browser.close();
  server.close();
  for (const [line, where] of found) console.log(`${line}\n    in ${where[0]}${where.length > 1 ? ` and ${where.length - 1} more` : ""}`);
  console.log(`axe: ${count} checks, ${found.size} problems`);
  process.exitCode = count && !found.size ? 0 : 1;
});
