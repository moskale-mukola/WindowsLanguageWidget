// Settings panel (settings.html). Pure helpers (normHex, cmpVersions,
// THEME_PRESETS) come from utils.js; I18N/applyI18n from i18n.js.
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const PRESETS = ["1E1E1E", "000000", "2D2D30", "0F0F0F", "1A1A2E", "16213E", "0D1117", "3C3C3C"];

const els = {
  uiLang: document.getElementById("uiLang"),
  theme: document.getElementById("theme"),
  size: document.getElementById("size"),
  sizeVal: document.getElementById("sizeVal"),
  opacity: document.getElementById("opacity"),
  opacityVal: document.getElementById("opacityVal"),
  radius: document.getElementById("radius"),
  radiusVal: document.getElementById("radiusVal"),
  swatches: document.getElementById("swatches"),
  colorPicker: document.getElementById("colorPicker"),
  hex: document.getElementById("hex"),
  aot: document.getElementById("aot"),
  autostart: document.getElementById("autostart"),
  autoUpdate: document.getElementById("autoUpdate"),
  blockHotkeys: document.getElementById("blockHotkeys"),
  showLock: document.getElementById("showLock"),
  showPin: document.getElementById("showPin"),
  showSettings: document.getElementById("showSettings"),
  customCss: document.getElementById("customCss"),
  resetBtn: document.getElementById("resetBtn"),
  checkUpdate: document.getElementById("checkUpdate"),
  exitBtn: document.getElementById("exitBtn"),
  lockLang: document.getElementById("lockLang"),
  hotkey: document.getElementById("hotkey"),
  hotkeyClear: document.getElementById("hotkeyClear"),
  hotkeyError: document.getElementById("hotkeyError"),
  hideFullscreen: document.getElementById("hideFullscreen"),
  rules: document.getElementById("rules"),
  addCurrentApp: document.getElementById("addCurrentApp"),
  addRule: document.getElementById("addRule"),
  openLog: document.getElementById("openLog"),
};

// Language codes of the installed layouts (from the backend).
let layouts = [];

// Local mirror of the backend settings, refreshed from every
// "settings-changed" broadcast (e.g. when the widget is moved or pinned).
let settings = null;

function buildSwatches() {
  PRESETS.forEach((hex) => {
    const d = document.createElement("div");
    d.className = "swatch";
    d.style.background = "#" + hex;
    d.dataset.hex = hex;
    d.addEventListener("click", () => setColor(hex));
    els.swatches.appendChild(d);
  });
}

function markActiveSwatch(hex) {
  [...els.swatches.children].forEach((s) =>
    s.classList.toggle("active", s.dataset.hex.toUpperCase() === hex.toUpperCase())
  );
}

// Send only the fields this panel changed. The backend merges them, saves,
// and broadcasts the full result to all windows (including the widget).
function apply(patch) {
  Object.assign(settings, patch);
  invoke("update_settings", { patch });
}

function setColor(hex) {
  const n = normHex(hex);
  if (!n) return;
  els.hex.value = "#" + n;
  els.colorPicker.value = "#" + n;
  markActiveSwatch(n);
  apply({ bg_color: n });
}

// Fills every control from the current `settings` object.
function populateUI() {
  els.theme.value = settings.theme || "default";
  els.size.value = Math.round(settings.scale * 100);
  els.sizeVal.textContent = els.size.value + "%";
  els.opacity.value = settings.opacity;
  els.opacityVal.textContent = settings.opacity + "%";
  els.radius.value = settings.radius;
  els.radiusVal.textContent = settings.radius + "px";
  els.hex.value = "#" + settings.bg_color;
  els.colorPicker.value = "#" + settings.bg_color;
  markActiveSwatch(settings.bg_color);
  els.aot.checked = settings.always_on_top;
  els.blockHotkeys.checked = settings.block_hotkeys === true;
  els.autoUpdate.checked = settings.auto_update !== false;
  els.showLock.checked = settings.show_lock !== false;
  els.showPin.checked = settings.show_pin !== false;
  els.showSettings.checked = settings.show_settings !== false;
  els.customCss.value = settings.custom_css || "";
  fillLangSelect(els.lockLang, settings.lock_lang || "", t("lock_lang_current", "Current layout"));
  els.hotkey.value = settings.lock_hotkey || "";
  els.hideFullscreen.checked = settings.hide_fullscreen === true;
  renderRules();
}

// <select> with a "default" first option plus every installed language.
// Keeps a saved code that is no longer installed, so it isn't lost silently.
function fillLangSelect(sel, value, defaultLabel) {
  const codes = layouts.includes(value) || !value ? layouts : [...layouts, value];
  sel.replaceChildren();
  const def = document.createElement("option");
  def.value = "";
  def.textContent = defaultLabel;
  sel.appendChild(def);
  for (const code of codes) {
    const o = document.createElement("option");
    o.value = code;
    o.textContent = code;
    sel.appendChild(o);
  }
  sel.value = value;
}

// ---------- Per-app rules ----------
function saveRules(rules) {
  apply({ game_rules: rules });
}

function renderRules() {
  const rules = settings.game_rules || [];
  els.rules.replaceChildren();
  rules.forEach((rule, idx) => {
    const row = document.createElement("div");
    row.className = "rule";
    const update = (patch) => {
      // Read the live list: an earlier edit in this row already replaced it.
      const cur = settings.game_rules || [];
      const next = cur.map((r, i) => (i === idx ? { ...r, ...patch } : r));
      saveRules(next);
    };

    const exe = document.createElement("input");
    exe.type = "text";
    exe.className = "plain";
    exe.spellcheck = false;
    exe.placeholder = t("rule_exe_placeholder", "game.exe");
    exe.value = rule.exe;
    exe.addEventListener("change", () => update({ exe: exe.value.trim() }));

    const lang = document.createElement("select");
    fillLangSelect(lang, rule.lang || "", t("rule_lang_default", "Lock language"));
    lang.addEventListener("change", () => update({ lang: lang.value }));

    const lockLabel = document.createElement("label");
    const lock = document.createElement("input");
    lock.type = "checkbox";
    lock.checked = !!rule.lock;
    lock.addEventListener("change", () => update({ lock: lock.checked }));
    lockLabel.append(lock, document.createTextNode(t("rule_lock", "Lock")));

    const del = document.createElement("button");
    del.textContent = "✕";
    del.title = t("remove", "Remove");
    del.addEventListener("click", () => {
      saveRules((settings.game_rules || []).filter((_, i) => i !== idx));
      renderRules();
    });

    row.append(exe, lang, lockLabel, del);
    els.rules.appendChild(row);
  });
}

function addRule(exe) {
  const rules = [...(settings.game_rules || [])];
  if (exe && rules.some((r) => r.exe.toLowerCase() === exe.toLowerCase())) return;
  rules.push({ exe: exe || "", lang: "", lock: true });
  saveRules(rules);
  renderRules();
}

// ---------- Wiring ----------
els.theme.addEventListener("change", () => {
  const patch = { theme: els.theme.value };
  const preset = THEME_PRESETS[patch.theme];
  if (preset) {
    Object.assign(patch, preset);
    els.radius.value = preset.radius;
    els.radiusVal.textContent = preset.radius + "px";
    els.opacity.value = preset.opacity;
    els.opacityVal.textContent = preset.opacity + "%";
    els.hex.value = "#" + preset.bg_color;
    els.colorPicker.value = "#" + preset.bg_color;
    markActiveSwatch(preset.bg_color);
  }
  apply(patch);
});

els.size.addEventListener("input", () => {
  els.sizeVal.textContent = els.size.value + "%";
  apply({ scale: els.size.value / 100 });
});

els.opacity.addEventListener("input", () => {
  els.opacityVal.textContent = els.opacity.value + "%";
  apply({ opacity: +els.opacity.value });
});

els.radius.addEventListener("input", () => {
  els.radiusVal.textContent = els.radius.value + "px";
  apply({ radius: +els.radius.value });
});

els.colorPicker.addEventListener("input", () => setColor(els.colorPicker.value));
els.hex.addEventListener("change", () => setColor(els.hex.value));

els.aot.addEventListener("change", () => {
  invoke("set_always_on_top", { value: els.aot.checked });
  apply({ always_on_top: els.aot.checked });
});

els.autostart.addEventListener("change", () => {
  invoke("set_autostart", { enabled: els.autostart.checked });
});

els.autoUpdate.addEventListener("change", () => {
  apply({ auto_update: els.autoUpdate.checked });
  if (els.autoUpdate.checked && pendingUpdate) installWhenIdle();
});

els.blockHotkeys.addEventListener("change", () => {
  apply({ block_hotkeys: els.blockHotkeys.checked });
});

els.showLock.addEventListener("change", () => apply({ show_lock: els.showLock.checked }));
els.showPin.addEventListener("change", () => apply({ show_pin: els.showPin.checked }));
els.showSettings.addEventListener("change", () => apply({ show_settings: els.showSettings.checked }));

els.customCss.addEventListener("input", () => apply({ custom_css: els.customCss.value }));

els.resetBtn.addEventListener("click", async () => {
  // reset_settings also broadcasts "settings-changed" to the widget.
  settings = await invoke("reset_settings");
  invoke("set_always_on_top", { value: settings.always_on_top });
  populateUI();
});

els.uiLang.addEventListener("change", () => {
  setUiLang(els.uiLang.value);
  populateUI(); // re-label the generated selects and rules
});

els.lockLang.addEventListener("change", () => apply({ lock_lang: els.lockLang.value }));

els.hotkey.addEventListener("keydown", (e) => {
  if (e.key === "Tab") return;
  e.preventDefault();
  if (e.key === "Escape") {
    els.hotkey.value = settings.lock_hotkey || "";
    els.hotkey.blur();
    return;
  }
  const combo = comboFromEvent(e);
  if (!combo) return;
  els.hotkey.value = combo;
  apply({ lock_hotkey: combo });
  els.hotkey.blur();
});

els.hotkeyClear.addEventListener("click", () => {
  els.hotkey.value = "";
  apply({ lock_hotkey: "" });
});

els.hideFullscreen.addEventListener("change", () =>
  apply({ hide_fullscreen: els.hideFullscreen.checked })
);

els.addRule.addEventListener("click", () => addRule(""));
els.addCurrentApp.addEventListener("click", async () => {
  const exe = await invoke("current_app_exe");
  if (exe) addRule(exe);
});

els.openLog.addEventListener("click", () => invoke("open_log_folder"));

// The backend reports whether the lock hotkey could be registered.
listen("hotkey-error", (e) => {
  els.hotkeyError.hidden = !e.payload;
});

els.checkUpdate.addEventListener("click", () => checkForUpdate(true));

els.exitBtn.addEventListener("click", () => invoke("quit_app"));

// Keep the local mirror fresh (widget moves/pins/locks change it). The form
// is NOT repopulated here: that would reset the caret while typing CSS.
listen("settings-changed", (e) => {
  settings = e.payload;
});

// Reflect autostart changes made from the tray menu while this panel is open.
listen("autostart-changed", (e) => {
  els.autostart.checked = !!e.payload;
});

// ---------- Updates ----------
// Primary path: tauri-plugin-updater reads latest.json from the latest GitHub
// release, verifies the installer's signature with the public key in
// tauri.conf.json, and installs in place (the app restarts).
// Fallback (offline, or an old release without latest.json): ask the GitHub
// API and show a link to the release page.
//
// Release notes come from the CHANGELOG.md section of that version (the
// release workflow puts it into the release body and latest.json).
const REPO = "moskale-mukola/WindowsLanguageWidget";
const AUTO_CHECK_EVERY_MS = 6 * 60 * 60 * 1000;
const LOCKED_RETRY_MS = 60 * 1000;

let currentVersion = "";
let pendingUpdate = null; // Update object from the updater plugin
let installing = false;

const up = {
  panel: document.getElementById("updatePanel"),
  title: document.getElementById("updateTitle"),
  notes: document.getElementById("updateNotes"),
  install: document.getElementById("updateInstall"),
  dismiss: document.getElementById("updateDismiss"),
  progress: document.getElementById("updateProgress"),
};

function t(key, fallback) {
  const dict = I18N[getUiLang()] || I18N.en;
  return dict[key] || fallback;
}

// Opens in the system browser (WebView2 would open target=_blank in a bare
// popup window inside the app).
function externalLink(url, text) {
  const a = document.createElement("a");
  a.href = url;
  a.textContent = text;
  a.addEventListener("click", (e) => {
    e.preventDefault();
    window.__TAURI__.opener.openUrl(a.href);
  });
  return a;
}

// Render release notes with textContent only (see parseNotes in utils.js).
function renderNotes(md, version) {
  const blocks = parseNotes(md);
  const nodes = [];
  let list = null;
  for (const b of blocks) {
    if (b.type === "li") {
      if (!list) nodes.push((list = document.createElement("ul")));
      const li = document.createElement("li");
      li.textContent = b.text;
      list.appendChild(li);
      continue;
    }
    list = null;
    const el = document.createElement(b.type === "h" ? "h4" : "p");
    el.textContent = b.text;
    nodes.push(el);
  }
  if (!nodes.length) {
    const p = document.createElement("p");
    p.appendChild(externalLink(`https://github.com/${REPO}/releases/tag/v${version}`, t("notes_link", "Release notes")));
    nodes.push(p);
  }
  up.notes.replaceChildren(...nodes);
}

function showPanel({ title, notes, version, installLabel, dismissLabel }) {
  up.title.textContent = title;
  renderNotes(notes, version);
  up.install.hidden = !installLabel;
  up.install.textContent = installLabel || "";
  up.install.disabled = false;
  up.dismiss.textContent = dismissLabel;
  up.dismiss.disabled = false;
  up.progress.textContent = "";
  up.panel.hidden = false;
}

up.dismiss.addEventListener("click", () => {
  up.panel.hidden = true;
});
up.install.addEventListener("click", () => {
  if (pendingUpdate) installUpdate(pendingUpdate);
});

function showAvailable(update) {
  showPanel({
    title: t("update_title", "Update available:") + " v" + update.version,
    notes: update.body,
    version: update.version,
    installLabel: t("update_now", "Install now"),
    dismissLabel: t("update_later", "Later"),
  });
}

async function checkForUpdate(manual) {
  const statusEl = document.getElementById("updateStatus");
  document.getElementById("version").textContent = "v" + currentVersion;
  if (installing) return;
  if (manual) statusEl.textContent = t("checking", "Checking…");

  let update = null;
  try {
    update = await window.__TAURI__.updater.check();
  } catch (_) {
    return checkGithubRelease(manual, statusEl);
  }
  if (!update) {
    pendingUpdate = null;
    statusEl.textContent = manual ? t("up_to_date", "Up to date") : "";
    return;
  }
  pendingUpdate = update;
  statusEl.textContent = t("update_available", "Update available:") + " v" + update.version;
  if (manual || !settings || settings.auto_update === false) {
    showAvailable(update);
    if (manual) invoke("open_settings");
  } else {
    installWhenIdle();
  }
}

// Automatic install, but never while the layout is locked: the user is
// probably in a game, and the app restarts for a few seconds.
async function installWhenIdle() {
  if (installing || !pendingUpdate) return;
  try {
    const status = await invoke("get_status");
    if (status.locked) {
      setTimeout(installWhenIdle, LOCKED_RETRY_MS);
      return;
    }
  } catch (_) {}
  installUpdate(pendingUpdate);
}

async function installUpdate(update) {
  if (installing) return;
  installing = true;
  if (up.panel.hidden) showAvailable(update);
  up.install.disabled = true;
  up.dismiss.disabled = true;
  let total = 0;
  let done = 0;
  const show = () => {
    const pct = total ? " " + Math.floor((done / total) * 100) + "%" : "";
    up.progress.textContent = t("update_downloading", "Downloading…") + pct;
  };
  show();
  try {
    await update.download((ev) => {
      if (ev.event === "Started") total = ev.data.contentLength || 0;
      if (ev.event === "Progress") done += ev.data.chunkLength;
      show();
    });
    up.progress.textContent = t("update_installing", "Installing… the app will restart");
    // The updater ends the process itself (no normal exit path), so save
    // settings and release the hotkey block first.
    await invoke("set_updating", { updating: true });
    await update.install();
  } catch (_) {
    await invoke("set_updating", { updating: false });
    installing = false;
    up.install.disabled = false;
    up.dismiss.disabled = false;
    up.progress.replaceChildren(
      document.createTextNode(t("update_error", "Update failed.") + " "),
      externalLink(`https://github.com/${REPO}/releases/latest`, t("update_manual", "Download manually"))
    );
    invoke("open_settings");
  }
}

// First start after an update: show what changed, once.
async function showWhatsNew(version) {
  let notes = "";
  try {
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/tags/v${version}`, {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (res.ok) notes = (await res.json()).body || "";
  } catch (_) {}
  showPanel({
    title: t("whats_new", "Updated to") + " v" + version,
    notes,
    version,
    installLabel: null,
    dismissLabel: t("ok", "OK"),
  });
  invoke("open_settings");
}

async function checkGithubRelease(manual, statusEl) {
  try {
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!res.ok) throw new Error("http " + res.status);
    const rel = await res.json();
    const latest = (rel.tag_name || "").replace(/^v/, "");
    if (latest && cmpVersions(latest, currentVersion) > 0) {
      const url = String(rel.html_url || "");
      statusEl.replaceChildren(
        externalLink(
          url.startsWith("https://github.com/") ? url : `https://github.com/${REPO}/releases`,
          t("update_available", "Update available:") + " v" + latest
        )
      );
    } else {
      statusEl.textContent = manual ? t("up_to_date", "Up to date") : "";
    }
  } catch (_) {
    // Offline or rate-limited.
    statusEl.textContent = manual ? t("update_failed", "Check failed") : "";
  }
}

// ---------- Init ----------
(async () => {
  const lang = getUiLang();
  els.uiLang.value = lang;
  applyI18n(lang);
  buildSwatches();
  layouts = await invoke("list_layouts");
  settings = await invoke("get_settings");
  populateUI();
  els.autostart.checked = await invoke("get_autostart");
  try {
    currentVersion = await window.__TAURI__.app.getVersion();
  } catch (_) {}
  const updatedTo = await invoke("take_whats_new");
  // Right after an update, show what changed and skip the startup check
  // (the panel is shared; the next periodic check runs in 6 hours).
  if (updatedTo) await showWhatsNew(updatedTo);
  else checkForUpdate(false);
  // This page lives for the whole app session (the window only hides).
  setInterval(() => checkForUpdate(false), AUTO_CHECK_EVERY_MS);
})();
