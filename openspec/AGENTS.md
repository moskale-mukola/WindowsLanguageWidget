# OpenSpec Instructions

Instructions for AI assistants that use spec-driven development (SDD) in this project.
Project context: `openspec/project.md`. Repository rules: `/CLAUDE.md`.

## Layout

```
openspec/
├─ project.md                  # context and conventions
├─ specs/<capability>/spec.md  # CURRENT truth: what the app does
└─ changes/
   ├─ <change-id>/             # PROPOSED: not built yet, or in progress
   │  ├─ proposal.md           # why + what changes + impact
   │  ├─ tasks.md              # implementation checklist
   │  ├─ design.md             # optional: technical decisions, for non-trivial changes
   │  └─ specs/<capability>/spec.md   # delta: ADDED / MODIFIED / REMOVED requirements
   └─ archive/YYYY-MM-DD-<change-id>/  # DONE: merged into specs/
```

Capabilities: `layout-indicator`, `layout-lock`, `hotkey-hard-block`, `widget-window`,
`settings`, `app-lifecycle`.

## When a proposal is needed

Needed for: new features or settings, changed behavior, breaking changes to settings or files,
new system side effects (registry, hooks, focus), and architecture changes.

Not needed for: bug fixes that restore the specified behavior, typos, formatting, dependency
bumps without behavior change, and new tests for existing behavior.

## Three stages

1. **Propose**: pick a verb-led kebab-case id (`add-per-app-lock`), then write `proposal.md`,
   `tasks.md`, optionally `design.md`, and the delta specs. Ask the user to approve it **before**
   writing code.
2. **Implement**: work through `tasks.md` in order and tick the boxes (`- [x]`). Add or adjust
   tests for every scenario you touch. Run `npm test`, `cargo fmt --check` and clippy.
3. **Archive**: apply the deltas to `specs/` and move the folder to
   `changes/archive/YYYY-MM-DD-<id>/`. Update `CHANGELOG.md` under `[Unreleased]`.

If the `openspec` CLI is installed (`npm i -g @fission-ai/openspec`), use it:
`openspec list`, `openspec show <id>`, `openspec validate <id> --strict`,
`openspec archive <id> --yes`. The format below is what the CLI validates.

## Spec format

```markdown
### Requirement: Short name
The system SHALL ... (one normative statement, SHALL/MUST)

#### Scenario: Short name
- **WHEN** something happens
- **THEN** the observable result
- **AND** another result
```

Every requirement needs at least one `#### Scenario:` (exactly four `#`).

## Delta format (in `changes/<id>/specs/<capability>/spec.md`)

```markdown
## ADDED Requirements
### Requirement: ...

## MODIFIED Requirements
### Requirement: <exact existing name>
<the FULL updated requirement with all scenarios, not just the changed lines>

## REMOVED Requirements
### Requirement: <exact existing name>
**Reason**: ...
**Migration**: ...

## RENAMED Requirements
- FROM: `### Requirement: Old`
- TO: `### Requirement: New`
```

## proposal.md template

```markdown
# Change: <short description>

## Why
<the problem, 1-3 sentences>

## What Changes
- <bullets; mark breaking changes with **BREAKING**>

## Impact
- Specs: <capabilities>
- Code: <files>
- System side effects: <registry/hooks/focus, or "none">
```

## tasks.md template

```markdown
## 1. Implementation
- [ ] 1.1 ...
## 2. Tests
- [ ] 2.1 ...
## 3. Docs
- [ ] 3.1 Update spec / ARCHITECTURE.md / README / CHANGELOG
```
