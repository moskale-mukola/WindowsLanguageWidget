## ADDED Requirements

### Requirement: Diagnostics log
The app SHALL write a small log of its decisions (placement, lock changes, rules, hotkey, updates) to
`app.log` in its config folder, keep it under about 2 MB, and never log keystrokes or window titles.
The settings panel SHALL open that folder.

#### Scenario: Log grows
- **WHEN** app.log reaches 1 MB
- **THEN** it is renamed to app.log.1 (replacing the old one) and a new app.log is started
