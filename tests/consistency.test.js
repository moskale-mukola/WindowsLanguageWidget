// Cross-file consistency checks that catch the "added it in one place,
// forgot the other" class of bugs. Run with: npm test
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { I18N } = require("../src/i18n.js");
const { THEME_PRESETS } = require("../src/utils.js");

const root = path.join(__dirname, "..");
const read = (p) => fs.readFileSync(path.join(root, p), "utf8");
const settingsHtml = read("src/settings.html");
const indexHtml = read("src/index.html");

test("all UI languages define the same keys", () => {
  const en = Object.keys(I18N.en).sort();
  for (const [lang, dict] of Object.entries(I18N)) {
    assert.deepEqual(Object.keys(dict).sort(), en, `I18N.${lang} keys differ from en`);
  }
});

test("every data-i18n key used in settings.html exists in I18N.en", () => {
  const keys = [...settingsHtml.matchAll(/data-i18n(?:-placeholder)?="([^"]+)"/g)].map((m) => m[1]);
  assert.ok(keys.length > 0);
  for (const k of keys) assert.ok(k in I18N.en, `missing I18N key: ${k}`);
});

test("theme <option>s, presets and widget CSS agree", () => {
  const options = [...settingsHtml.matchAll(/<option value="([^"]+)" data-i18n="theme_/g)].map((m) => m[1]);
  assert.deepEqual(options.sort(), Object.keys(THEME_PRESETS).sort());
  for (const t of options) {
    if (t === "default") continue; // default styling has no [data-theme] block
    assert.ok(indexHtml.includes(`[data-theme="${t}"]`), `index.html has no CSS for theme ${t}`);
  }
});

test("app version is the same in package.json, Cargo.toml and tauri.conf.json", () => {
  const pkg = JSON.parse(read("package.json")).version;
  const conf = JSON.parse(read("src-tauri/tauri.conf.json")).version;
  const cargo = read("src-tauri/Cargo.toml").match(/^version\s*=\s*"([^"]+)"/m)[1];
  assert.equal(conf, cargo, "tauri.conf.json vs Cargo.toml");
  assert.equal(pkg, cargo, "package.json vs Cargo.toml");
});

test("frontend only invokes commands the backend registers", () => {
  const main = read("src-tauri/src/main.rs");
  const handler = main.match(/generate_handler!\[([\s\S]*?)\]/)[1];
  const registered = new Set(handler.split(",").map((s) => s.trim()).filter(Boolean));
  for (const file of ["src/widget.js", "src/settings.js"]) {
    for (const m of read(file).matchAll(/invoke\("([a-z_]+)"/g)) {
      assert.ok(registered.has(m[1]), `${file} invokes unregistered command ${m[1]}`);
    }
  }
});
