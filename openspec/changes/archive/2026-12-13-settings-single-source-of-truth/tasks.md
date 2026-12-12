## 1. Implementation
- [x] 1.1 Move `Settings` into `settings.rs` with `apply_patch` and `reset_preserving_state`
- [x] 1.2 Add `AppState.settings`, `update_settings`, and broadcast on every change
- [x] 1.3 Persist `layout_locked` in `toggle_lock`
- [x] 1.4 Widget: send `{pos_x,pos_y}` / `{pos_locked}` patches only
- [x] 1.5 Settings panel: send per-control patches, keep the local mirror from broadcasts

## 2. Tests
- [x] 2.1 Rust: patch merges only the given keys, rejects bad types, ignores unknown keys
- [x] 2.2 Rust: reset keeps position and locks
- [x] 2.3 JS: every invoked command is registered in the backend

## 3. Docs
- [x] 3.1 settings spec, ARCHITECTURE.md, CHANGELOG
