# Change: Make the backend the single source of truth for settings

## Why
Each window kept its own full copy of the settings and saved the whole object. The settings
panel loads once, at startup, so any change made there saved its stale `pos_x`/`pos_y`/
`pos_locked`/`layout_locked` and broadcast them to the widget. That unpinned the widget and
saved an old position and lock state.

## What Changes
- New command `update_settings(patch)` merges only the given keys. It replaces `save_settings(settings)`.
- The backend keeps the settings in memory (`AppState.settings`), saves them, and broadcasts
  `settings-changed` to all windows after every change, including `reset_settings`.
- `toggle_lock` persists `layout_locked` itself.
- Pure logic is extracted into `settings.rs` and `lock.rs`, with unit tests.

## Impact
- Specs: settings ("Single source of truth" requirement added)
- Code: `src-tauri/src/{main,settings,lock}.rs`, `src/{widget,settings}.js`
- System side effects: none. The settings file format is unchanged.
