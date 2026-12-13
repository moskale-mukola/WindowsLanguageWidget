# Change: game rules

## Why
You have to remember to lock before playing and unlock after. Games should get their language automatically.

## What Changes
- New setting `game_rules`: a list of `{ exe, lang, lock }`.
- When an app whose executable name matches a rule becomes the active window: switch it to `lang` (or the lock language) and, if `lock`, lock the layout. When the user leaves it, an automatic lock is released.
- Rules act only on enter/leave, so a manual unlock inside the game is respected until you leave it. A lock set by a rule is not saved as `layout_locked`.
- Settings panel: list of rules, "Add current app", language select and lock checkbox per rule.
- Exe name read with `QueryFullProcessImageNameW` (works for elevated games too).

## Impact
- Specs: layout-lock
- Release: 1.4.0
