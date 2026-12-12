## ADDED Requirements

### Requirement: Single source of truth
The backend SHALL hold the only authoritative copy of the settings. Windows SHALL change
settings only by sending a partial patch that contains just the changed fields. After every change
the backend SHALL save the settings and broadcast the full result to all windows.
A patch that is not an object, or that has a value of the wrong type, SHALL be rejected without changes.
Unknown keys SHALL be ignored.

#### Scenario: Settings change after the widget was moved
- **WHEN** the user moves or pins the widget and then changes the opacity in the settings panel
- **THEN** the saved position, pin state and lock state stay as the widget set them

#### Scenario: Widget follows settings
- **WHEN** a setting changes in the panel
- **THEN** the widget applies it immediately
