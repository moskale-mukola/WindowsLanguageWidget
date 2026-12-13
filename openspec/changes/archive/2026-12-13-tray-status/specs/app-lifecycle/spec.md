## ADDED Requirements

### Requirement: Tray shows layout and lock state
The tray icon SHALL show the current layout's two-letter code, drawn differently while locked, and the
tooltip SHALL name the layout and lock state. The tray menu SHALL have a "Lock layout" check item that
toggles the lock like the widget's lock button.

#### Scenario: Layout changes
- **WHEN** the active window switches from EN to UK
- **THEN** the tray icon shows "UK" and the tooltip says "UK"

#### Scenario: Locked
- **WHEN** the layout is locked to EN
- **THEN** the icon uses the accent tile with a lock bar, the tooltip says "EN · locked", and "Lock layout" is checked
