# layout-lock Specification

## Purpose
Keep the active window's keyboard layout fixed while the user plays, so accidental
`Alt+Shift` / `Ctrl+Shift` presses don't change it.

## Requirements

### Requirement: Toggle the lock from the widget
The system SHALL lock or unlock the layout when the user clicks the lock button. Locking
SHALL capture the active external window's current layout as the target.

#### Scenario: Lock
- **WHEN** the active app uses `EN` and the user clicks the lock button
- **THEN** the lock is on, the target is `EN`, and the lock icon and language label turn the accent color

#### Scenario: Unlock
- **WHEN** the lock is on and the user clicks the lock button
- **THEN** the lock is off and the widget shows the live layout again

### Requirement: Snap back to the target
While locked, the system SHALL send a layout-change request back to the target whenever the
active external window's language differs from the target's language. Requests SHALL be
throttled to at most one per 100 ms. Layouts with the same language id SHALL count as equal.

#### Scenario: Accidental Alt+Shift
- **WHEN** the lock is on with target `EN` and the layout switches to `UK`
- **THEN** the system requests `EN` for that window within about 200 ms

#### Scenario: Same language, different variant
- **WHEN** the current layout has the same language id as the target but a different variant
- **THEN** no request is sent

### Requirement: Stable display while locked
While locked, the widget SHALL show the target language instead of the live one.

#### Scenario: Brief switch before snap-back
- **WHEN** the layout briefly becomes `UK` and is snapped back to `EN`
- **THEN** the widget shows `EN` the whole time

### Requirement: Lock state persists
The lock state SHALL be saved and restored on the next start. The target SHALL be
re-captured from the active window at start.

#### Scenario: Restart while locked
- **WHEN** the app is closed while locked and started again
- **THEN** the lock is on, with the active window's current layout as the target

### Requirement: Deliberate switches stay possible
The system SHALL NOT block `Win+Space` or the taskbar language indicator.

#### Scenario: Win+Space while locked
- **WHEN** the lock is on and the user presses `Win+Space`
- **THEN** Windows shows its layout switcher (the snap-back may still apply afterwards)
