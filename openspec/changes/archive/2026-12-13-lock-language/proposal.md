# Change: lock language

## Why
Locking takes whatever layout is active at that moment. If you lock while in Ukrainian, you are locked to Ukrainian; you want "always lock to EN".

## What Changes
- New setting `lock_lang` ("" = current layout, default; or a language code such as "EN").
- On lock, the target is the installed layout with that language; if it is not installed, the current layout.
- Settings panel: "Lock to" select with "Current layout" plus the installed languages (`list_layouts`).

## Impact
- Specs: layout-lock
- Release: 1.4.0
