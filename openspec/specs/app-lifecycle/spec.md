# app-lifecycle Specification

## Purpose
Startup, single instance, tray, autostart, updates and exit.

## Requirements

### Requirement: Single instance
Only one instance SHALL run. Launching a second copy SHALL show the running widget, display an
"already running" notice, and exit the new process.

#### Scenario: Launch twice
- **WHEN** the app is running and the user starts it again
- **THEN** a notice says it is already running, and only one widget exists

### Requirement: Tray menu
A tray icon SHALL offer Settings, Autostart (a check item) and Exit.

#### Scenario: Exit from the tray
- **WHEN** the user picks Exit
- **THEN** the app exits and any hard block is released

### Requirement: Autostart
Autostart SHALL be toggled from the tray or the settings panel, and both SHALL always show the same state.

#### Scenario: Toggle in the tray with the panel open
- **WHEN** the settings panel is open and the user toggles Autostart in the tray
- **THEN** the panel checkbox updates as well

### Requirement: Update check
The settings panel SHALL show the current version and check the latest GitHub release on open
(silently) and on request (with status). A newer version SHALL be shown as a link that points
only to github.com.

#### Scenario: Newer release exists
- **WHEN** the latest release tag is greater than the current version
- **THEN** "Update available: vX.Y.Z" links to the release page

#### Scenario: Open the update link
- **WHEN** the user clicks the update link
- **THEN** the release page opens in the default system browser, not inside the app

#### Scenario: Offline
- **WHEN** the check fails during a manual check
- **THEN** "Check failed" is shown, and nothing is shown for the silent check

### Requirement: Settings window lifecycle
Closing the settings window SHALL hide it, not destroy it.

#### Scenario: Close and reopen
- **WHEN** the user closes the settings window and opens it again
- **THEN** it appears immediately with its current state
