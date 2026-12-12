// Widget window (index.html). Pure helpers (hexToRgba) come from utils.js.
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { getCurrentWindow } = window.__TAURI__.window;

const card = document.getElementById("card");
const langEl = document.getElementById("lang");
const pinBtn = document.getElementById("pin");
const lockBtn = document.getElementById("lock");
const gearBtn = document.getElementById("gear");
const customCssEl = document.getElementById("custom-css");

// Local read-only mirror of the backend settings. Replaced wholesale on every
// "settings-changed" broadcast; never written back as a whole.
let settings = null;

// ---------- Appearance ----------
function applyAppearance(s) {
  const base = 16 * (s.scale || 1);
  card.style.fontSize = base + "px";
  card.style.borderRadius = (s.radius || 0) * (s.scale || 1) + "px";
  card.style.background = hexToRgba(s.bg_color || "1E1E1E", s.opacity ?? 100);
  card.dataset.theme = s.theme || "default";
  card.classList.toggle("pinned", !!s.pos_locked);
  updateDragRegion(!!s.pos_locked);
  lockBtn.style.display = (s.show_lock !== false) ? "flex" : "none";
  const stack = document.querySelector(".stack");
  if (stack) {
    stack.style.display = ((s.show_pin !== false) || (s.show_settings !== false)) ? "flex" : "none";
    pinBtn.style.display = (s.show_pin !== false) ? "flex" : "none";
    gearBtn.style.display = (s.show_settings !== false) ? "flex" : "none";
  }
  customCssEl.textContent = s.custom_css || "";
  requestAnimationFrame(fitWindow);
}

function fitWindow() {
  const rect = card.getBoundingClientRect();
  const w = Math.ceil(rect.width) + 4;
  const h = Math.ceil(rect.height) + 4;
  invoke("resize_widget", { width: w, height: h });
}

// Drag works on the card *and* the language label / main row (buttons are
// excluded so their clicks still register). Pinning disables dragging on all.
const DRAG_ELS = [card, langEl, document.querySelector(".main")];
function updateDragRegion(pinned) {
  DRAG_ELS.forEach((el) => {
    if (!el) return;
    if (pinned) el.removeAttribute("data-tauri-drag-region");
    else el.setAttribute("data-tauri-drag-region", "");
  });
}

// ---------- Status ----------
function applyStatus(lang, locked) {
  langEl.textContent = lang;
  card.classList.toggle("locked", !!locked);
}

// ---------- Context menu ----------
card.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  e.stopPropagation();
  invoke("open_settings");
});

// ---------- Actions ----------
lockBtn.addEventListener("click", async (e) => {
  e.stopPropagation();
  // The backend flips the lock, persists layout_locked and broadcasts.
  const locked = await invoke("toggle_lock");
  card.classList.toggle("locked", locked);
});

pinBtn.addEventListener("click", (e) => {
  e.stopPropagation();
  if (!settings) return;
  const pos_locked = !settings.pos_locked;
  settings.pos_locked = pos_locked;
  card.classList.toggle("pinned", pos_locked);
  updateDragRegion(pos_locked);
  persist({ pos_locked });
});

gearBtn.addEventListener("click", (e) => {
  e.stopPropagation();
  invoke("open_settings");
});

// Send only the changed fields; the backend merges them into its single copy
// and broadcasts the result as "settings-changed" to every window.
function persist(patch) {
  return invoke("update_settings", { patch });
}

// ---------- Position persistence ----------
let moveTimer = null;
getCurrentWindow().onMoved(({ payload }) => {
  if (!settings) return;
  clearTimeout(moveTimer);
  moveTimer = setTimeout(async () => {
    const factor = await getCurrentWindow().scaleFactor();
    persist({
      pos_x: Math.round(payload.x / factor),
      pos_y: Math.round(payload.y / factor),
    });
  }, 400);
});

// ---------- Live updates ----------
listen("layout", (e) => applyStatus(e.payload.lang, e.payload.locked));
listen("settings-changed", (e) => {
  settings = e.payload;
  applyAppearance(settings);
});

// ---------- Init ----------
(async () => {
  settings = await invoke("get_settings");
  applyAppearance(settings);
  const status = await invoke("get_status");
  applyStatus(status.lang, status.locked);
})();
