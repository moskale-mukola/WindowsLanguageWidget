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
  blockHotkeys: document.getElementById("blockHotkeys"),
  showLock: document.getElementById("showLock"),
  showPin: document.getElementById("showPin"),
  showSettings: document.getElementById("showSettings"),
  customCss: document.getElementById("customCss"),
  resetBtn: document.getElementById("resetBtn"),
  checkUpdate: document.getElementById("checkUpdate"),
  exitBtn: document.getElementById("exitBtn"),
};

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
  els.showLock.checked = settings.show_lock !== false;
  els.showPin.checked = settings.show_pin !== false;
  els.showSettings.checked = settings.show_settings !== false;
  els.customCss.value = settings.custom_css || "";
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

els.uiLang.addEventListener("change", () => setUiLang(els.uiLang.value));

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

// ---------- Update check ----------
const REPO = "moskale-mukola/WindowsLanguageWidget";

let currentVersion = "";

async function checkForUpdate(manual) {
  const verEl = document.getElementById("version");
  const statusEl = document.getElementById("updateStatus");
  const dict = I18N[getUiLang()] || I18N.en;
  verEl.textContent = "v" + currentVersion;
  if (manual) statusEl.textContent = dict.checking || "Checking…";
  try {
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!res.ok) throw new Error("http " + res.status);
    const rel = await res.json();
    const latest = (rel.tag_name || "").replace(/^v/, "");
    if (latest && cmpVersions(latest, currentVersion) > 0) {
      // Build the link with DOM APIs (not innerHTML): the response is remote
      // data and this page can invoke backend commands.
      const a = document.createElement("a");
      const url = String(rel.html_url || "");
      a.href = url.startsWith("https://github.com/") ? url : `https://github.com/${REPO}/releases`;
      // WebView2 would open target=_blank in its own bare popup window, so
      // hand the URL to the system browser via the opener plugin instead.
      a.addEventListener("click", (e) => {
        e.preventDefault();
        window.__TAURI__.opener.openUrl(a.href);
      });
      a.textContent = (dict.update_available || "Update available:") + " v" + latest;
      statusEl.replaceChildren(a);
    } else {
      statusEl.textContent = manual ? (dict.up_to_date || "Up to date") : "";
    }
  } catch (_) {
    // Offline or rate-limited.
    statusEl.textContent = manual ? (dict.update_failed || "Check failed") : "";
  }
}

// ---------- Init ----------
(async () => {
  const lang = getUiLang();
  els.uiLang.value = lang;
  applyI18n(lang);
  buildSwatches();
  settings = await invoke("get_settings");
  populateUI();
  els.autostart.checked = await invoke("get_autostart");
  try {
    currentVersion = await window.__TAURI__.app.getVersion();
    checkForUpdate(false);
  } catch (_) {}
})();
