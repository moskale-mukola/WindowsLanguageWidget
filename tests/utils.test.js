// Run with: npm test  (Node's built-in test runner, no dependencies)
const test = require("node:test");
const assert = require("node:assert/strict");
const { hexToRgba, normHex, cmpVersions, THEME_PRESETS, comboFromEvent } = require("../src/utils.js");

test("hexToRgba converts hex + opacity percent", () => {
  assert.equal(hexToRgba("1E1E1E", 100), "rgba(30, 30, 30, 1)");
  assert.equal(hexToRgba("#ff0080", 50), "rgba(255, 0, 128, 0.5)");
});

test("hexToRgba clamps opacity and survives bad input", () => {
  assert.equal(hexToRgba("000000", 150), "rgba(0, 0, 0, 1)");
  assert.equal(hexToRgba("000000", -5), "rgba(0, 0, 0, 0)");
  assert.equal(hexToRgba("zzz", 100), "rgba(30, 30, 30, 1)");
  assert.equal(hexToRgba("000000", undefined), "rgba(0, 0, 0, 1)");
});

test("normHex accepts 6-digit hex with or without #", () => {
  assert.equal(normHex("#abcdef"), "ABCDEF");
  assert.equal(normHex("  123456 "), "123456");
  assert.equal(normHex("#abc"), null);
  assert.equal(normHex("gggggg"), null);
});

test("cmpVersions orders semver-ish strings", () => {
  assert.ok(cmpVersions("1.2.0", "1.1.9") > 0);
  assert.ok(cmpVersions("v1.10.0", "1.9.0") > 0);
  assert.ok(cmpVersions("1.2", "1.2.1") < 0);
  assert.equal(cmpVersions("v1.2.0", "1.2"), 0);
});

test("every theme preset has a valid color, radius and opacity", () => {
  for (const [name, p] of Object.entries(THEME_PRESETS)) {
    assert.ok(normHex(p.bg_color), `${name}: bg_color`);
    assert.ok(p.radius >= 0 && p.radius <= 30, `${name}: radius in slider range`);
    assert.ok(p.opacity >= 20 && p.opacity <= 100, `${name}: opacity in slider range`);
  }
});

test("comboFromEvent builds hotkey text the backend parses", () => {
  assert.equal(comboFromEvent({ ctrlKey: true, altKey: true, code: "KeyL" }), "Ctrl+Alt+L");
  assert.equal(comboFromEvent({ shiftKey: true, metaKey: true, code: "Digit5" }), "Shift+Super+5");
  assert.equal(comboFromEvent({ ctrlKey: true, code: "F9" }), "Ctrl+F9");
  assert.equal(comboFromEvent({ ctrlKey: true, code: "ControlLeft" }), null, "modifier only");
  assert.equal(comboFromEvent({ code: "KeyL" }), null, "no modifier");
  assert.equal(comboFromEvent({ ctrlKey: true, code: "IntlBackslash" }), null, "unsupported key");
});
