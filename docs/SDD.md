# Spec-Driven Development with AI

How we use AI agents (Claude Code) to develop this project: specs first, then code, then
verification.

## Sources of truth

| What | Where |
|---|---|
| What the app must do | `openspec/specs/<capability>/spec.md` |
| What we plan to change | `openspec/changes/<id>/` |
| How it works | `docs/ARCHITECTURE.md` |
| Rules for agents | `CLAUDE.md`, `openspec/AGENTS.md` |
| What shipped | `CHANGELOG.md` |

When code and spec disagree, the **spec** wins. Either fix the code, or change the spec through a
proposal. Never change both silently.

## Choose the route

```
Is this a typo, formatting, a dependency bump, or a new test for existing behavior?
  → just do it.
Does it restore behavior that a spec already describes (a bug)?
  → Bug route.
Otherwise (new feature or setting, changed behavior, new system side effects)
  → Change route.
```

### Bug route

1. Find the requirement or scenario that is violated. If none exists, the behavior is unspecified:
   add the scenario to the spec as part of the fix.
2. Reproduce the bug. If the logic is pure, write a **failing test** first (`lock.rs`, `settings.rs`,
   `utils.js`). If it depends on Win32 or the UI, extract the decision into a pure function so
   it can be tested, or describe the manual reproduction steps.
3. Fix it, run all checks, and add a `CHANGELOG.md` `[Unreleased] → Fixed` entry.

### Change route

1. **Propose.** The agent writes `openspec/changes/<id>/` (proposal, tasks, delta specs, and
   `design.md` if the change affects threads, hooks, the registry or focus). **The user approves it before
   any code is written.**
2. **Implement.** Follow `tasks.md`, tick the boxes, and write tests for every new scenario.
3. **Verify.** Automated checks plus the manual checklist below.
4. **Archive.** Merge the deltas into `specs/`, move the folder to `changes/archive/<date>-<id>/`, and update
   the CHANGELOG and README if users will notice the change.

## Prompts that work

- "Read CLAUDE.md and openspec/specs. Propose a change `add-<x>` for: ... Don't write code yet."
- "The proposal `add-<x>` is approved. Implement it task by task and run the checks."
- "Bug: <symptom>. Find the violated spec scenario, write a failing test, then fix it."
- "Archive `add-<x>`: update specs/, CHANGELOG, and move it to the archive."

## Definition of done

- [ ] `npm test` passes (JS + Rust)
- [ ] `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean
- [ ] Every new or changed scenario has an automated test, or a manual check listed below
- [ ] The specs match the behavior. ARCHITECTURE.md is updated if the mechanics changed
- [ ] CHANGELOG `[Unreleased]` is updated
- [ ] New UI strings exist in both `en` and `uk`

## Manual checklist (things automated tests cannot cover)

Back up `%APPDATA%\com.mykolamoskal.windowslanguagewidget\` first, and quit the installed copy.

1. `npm run dev`. The widget appears and shows the active app's layout. Alt+Shift in Notepad updates it.
2. Click the lock in Notepad, press Alt+Shift. The layout snaps back and the widget stays on the target.
3. Click the widget's buttons while typing in Notepad. The caret stays in Notepad.
4. Move and pin the widget, change the opacity in Settings, restart. The position, pin and lock are kept.
5. Enable the hard block and lock. Alt+Shift does nothing anywhere, and `Win+Space` still works.
   Unlock and check `reg query "HKCU\Keyboard Layout\Toggle"`: the values are back to what they were before.
6. With the hard block on and locked, kill the process in Task Manager and start it again. The hotkeys are restored.
7. Start a second instance: you see the "already running" notice.
