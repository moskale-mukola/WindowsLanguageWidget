# Change: lock hotkey

## Why
Toggling the lock means reaching for the widget with the mouse, which is awkward mid-game.

## What Changes
- New setting `lock_hotkey` (default "Ctrl+Alt+L", empty = off), registered with `RegisterHotKey` through tauri-plugin-global-shortcut (not a keyboard hook). While registered, the combination is reserved for the widget in all apps.
- Settings panel: a field that records the pressed combination, plus a clear button. If registering fails (taken by another app), the panel shows it.

## Impact
- Specs: layout-lock
- Release: 1.4.0
