# Change: diagnostics log

## Why
The invisible-widget bug took a reproduction to diagnose. A log of placement, lock and update decisions would have shown it at once.

## What Changes
- `app.log` in the config folder: one line per event (start, version, monitors and placement, lock/unlock and why, rules, hotkey, updates, errors). Rotated to `app.log.1` at 1 MB.
- Settings panel: "Open log folder" button.
- No keystrokes or window titles are logged, only executable names that match rules.

## Impact
- Specs: app-lifecycle
- Release: 1.4.0
