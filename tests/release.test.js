const test = require("node:test");
const assert = require("node:assert/strict");
const { changelogSection } = require("../scripts/changelog-section.js");
const { parseNotes } = require("../src/utils.js");

const CHANGELOG = `# Changelog

## [Unreleased]

- wip

## [1.3.0] - 2026-12-14

### Fixed

- Widget no longer disappears
  after a restart.

## [1.2.0] - 2026-07-14

- old
`;

test("changelogSection extracts exactly one version", () => {
  assert.equal(
    changelogSection(CHANGELOG, "v1.3.0"),
    "### Fixed\n\n- Widget no longer disappears\n  after a restart."
  );
  assert.equal(changelogSection(CHANGELOG, "1.2.0"), "- old");
  assert.equal(changelogSection(CHANGELOG, "9.9.9"), null);
});

test("parseNotes turns markdown into safe text blocks", () => {
  assert.deepEqual(parseNotes(changelogSection(CHANGELOG, "1.3.0")), [
    { type: "h", text: "Fixed" },
    { type: "li", text: "Widget no longer disappears after a restart." },
  ]);
  assert.deepEqual(parseNotes("Some **bold** `code`\nmore\n\n- a\n- b"), [
    { type: "p", text: "Some bold code more" },
    { type: "li", text: "a" },
    { type: "li", text: "b" },
  ]);
  assert.deepEqual(parseNotes(""), []);
  assert.deepEqual(parseNotes(null), []);
});

test("<script> in notes stays plain text", () => {
  assert.deepEqual(parseNotes("<script>alert(1)</script>"), [
    { type: "p", text: "<script>alert(1)</script>" },
  ]);
});
