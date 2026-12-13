## ADDED Requirements

### Requirement: Lock language
The user SHALL be able to choose the language the lock uses: "Current layout" (default) or one of the
installed layouts.

#### Scenario: Fixed language
- **WHEN** "Lock to" is EN and the user locks while the active window is in UK
- **THEN** the target is the EN layout and the window is switched to EN

#### Scenario: Language not installed
- **WHEN** the chosen language is no longer installed
- **THEN** the lock uses the current layout
