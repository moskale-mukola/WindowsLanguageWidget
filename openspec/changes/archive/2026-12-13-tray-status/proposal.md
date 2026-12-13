# Change: tray status

## Why
When the widget is hidden behind something or on another monitor, there is no way to see the layout or lock state, or to lock without finding the widget.

## What Changes
- The tray icon is drawn at runtime: the two-letter layout (EN/UK) on a dark tile, or on an accent tile with a lock bar while locked.
- The tray tooltip says "EN" or "EN · locked".
- The tray menu gets a "Lock layout" check item.
- Pure icon rendering in `tray_icon.rs` (bitmap font), unit-tested.

## Impact
- Specs: app-lifecycle
- Release: 1.4.0
