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

// Turn release notes (the CHANGELOG section in Markdown) into simple blocks
// that the UI renders with textContent: no HTML from the network ever
// reaches innerHTML. Supports headings, bullet lists (with indented
// continuation lines) and paragraphs; inline ** and ` marks are dropped.
function parseNotes(md) {
  const blocks = [];
  const clean = (s) => s.replace(/\*\*|`/g, "").trim();
  for (const raw of String(md || "").replace(/\r\n/g, "\n").split("\n")) {
    const line = raw.replace(/\s+$/, "");
    const last = blocks[blocks.length - 1];
    let m;
    if (!line.trim()) {
      if (last) last.closed = true;
    } else if ((m = line.match(/^#{1,6}\s+(.*)$/))) {
      blocks.push({ type: "h", text: clean(m[1]), closed: true });
    } else if ((m = line.match(/^\s*[-*]\s+(.*)$/))) {
      blocks.push({ type: "li", text: clean(m[1]) });
    } else if (last && !last.closed && last.type !== "h") {
      last.text += " " + clean(line);
    } else {
      blocks.push({ type: "p", text: clean(line) });
    }
  }
  return blocks.map(({ type, text }) => ({ type, text }));
}

// Hotkey text ("Ctrl+Alt+L") from a keydown event, in the format the
// backend's global-shortcut parser accepts. null while only modifiers are
// held, or when no modifier is held (a bare key would block typing it).
function comboFromEvent(e) {
  const mods = [];
  if (e.ctrlKey) mods.push("Ctrl");
  if (e.altKey) mods.push("Alt");
  if (e.shiftKey) mods.push("Shift");
  if (e.metaKey) mods.push("Super");
  const code = e.code || "";
  if (!mods.length || /^(Control|Alt|Shift|Meta|OS)(Left|Right)?$/.test(code)) return null;
  let key = code;
  let m;
  if ((m = code.match(/^Key([A-Z])$/))) key = m[1];
  else if ((m = code.match(/^Digit(\d)$/))) key = m[1];
  else if (!/^(F\d{1,2}|Numpad\w+|Arrow\w+|Space|Home|End|PageUp|PageDown|Insert|Delete|Backquote|Minus|Equal|BracketLeft|BracketRight|Backslash|Semicolon|Quote|Comma|Period|Slash)$/.test(code))
    return null;
  return [...mods, key].join("+");
}

if (typeof module !== "undefined") {
  module.exports = { hexToRgba, normHex, cmpVersions, THEME_PRESETS, parseNotes, comboFromEvent };
}
