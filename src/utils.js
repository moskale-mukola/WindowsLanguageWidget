// Pure helpers shared by the widget and the settings panel.
// Loaded as a classic <script> (globals) in the WebViews, and as a CommonJS
// module by the Node test runner (tests/*.test.js). No DOM/Tauri access here.

// "1E1E1E" or "#1e1e1e" + 0..100 -> "rgba(30, 30, 30, 0.5)". Falls back to
// the default background if the hex is malformed.
function hexToRgba(hex, opacityPct) {
  const n = normHex(String(hex ?? "")) || "1E1E1E";
  const r = parseInt(n.slice(0, 2), 16);
  const g = parseInt(n.slice(2, 4), 16);
  const b = parseInt(n.slice(4, 6), 16);
  const pct = Number.isFinite(+opacityPct) ? +opacityPct : 100;
  const a = Math.max(0, Math.min(100, pct)) / 100;
  return `rgba(${r}, ${g}, ${b}, ${a})`;
}

// Normalize user input to "RRGGBB" (uppercase, no '#'); null if invalid.
function normHex(v) {
  v = String(v).replace("#", "").trim();
  return /^[0-9a-fA-F]{6}$/.test(v) ? v.toUpperCase() : null;
}

// Returns >0 if a>b, <0 if a<b, 0 if equal. Compares dot-separated numbers,
// tolerating a leading "v".
function cmpVersions(a, b) {
  const pa = a.replace(/^v/, "").split(".").map((n) => parseInt(n, 10) || 0);
  const pb = b.replace(/^v/, "").split(".").map((n) => parseInt(n, 10) || 0);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    const d = (pa[i] || 0) - (pb[i] || 0);
    if (d) return d;
  }
  return 0;
}

// Baseline appearance applied when a theme is picked; sliders can still be
// adjusted afterward on top of it. Keys must match the <option> values in
// settings.html and the [data-theme] selectors in index.html.
const THEME_PRESETS = {
  "default": { bg_color: "1E1E1E", radius: 16, opacity: 100 },
  "win11-light": { bg_color: "F3F3F3", radius: 10, opacity: 95 },
  "win11-dark": { bg_color: "202020", radius: 10, opacity: 95 },
  "minimal": { bg_color: "000000", radius: 6, opacity: 55 },
  "futuristic": { bg_color: "0D0D14", radius: 8, opacity: 90 },
};

if (typeof module !== "undefined") {
  module.exports = { hexToRgba, normHex, cmpVersions, THEME_PRESETS };
}
