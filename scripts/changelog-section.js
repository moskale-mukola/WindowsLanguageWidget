// Print the CHANGELOG.md section for one version, e.g.
//   node scripts/changelog-section.js 1.3.0
// Used by the release workflow as the GitHub release body, which also
// becomes the update notes the app shows. Exits with 1 if there is no
// "## [1.3.0]" section, so a release can't ship without a changelog entry.
const fs = require("node:fs");
const path = require("node:path");

function changelogSection(text, version) {
  const lines = text.replace(/\r\n/g, "\n").split("\n");
  const v = version.replace(/^v/, "");
  const start = lines.findIndex((l) => l.startsWith(`## [${v}]`));
  if (start < 0) return null;
  let end = lines.findIndex((l, i) => i > start && /^## \[/.test(l));
  if (end < 0) end = lines.length;
  const body = lines.slice(start + 1, end).join("\n").trim();
  return body || null;
}

module.exports = { changelogSection };

if (require.main === module) {
  const version = process.argv[2];
  const file = path.join(__dirname, "..", "CHANGELOG.md");
  const body = version && changelogSection(fs.readFileSync(file, "utf8"), version);
  if (!body) {
    console.error(`CHANGELOG.md has no non-empty "## [${version}]" section`);
    process.exit(1);
  }
  process.stdout.write(body + "\n");
}
