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

### Requirement: Self-update
The app SHALL check for a newer signed release (`latest.json` of the latest GitHub release)
at startup, every 6 hours, and when the user clicks "Check for updates". It SHALL install only
installers whose signature matches the public key built into the app. Installing SHALL release
the hard block and save the settings first, and the app SHALL restart into the new version.

#### Scenario: Update found with auto-update off
- **WHEN** a newer version exists and "Install updates automatically" is off
- **THEN** a panel at the top of the settings shows "Update available: vX.Y.Z", its release
  notes, "Install now" and "Later"

#### Scenario: Update found with auto-update on
- **WHEN** a newer version exists, auto-update is on, and the layout is not locked
- **THEN** it is downloaded and installed without asking, and the app restarts

#### Scenario: Locked while an update is waiting
- **WHEN** auto-update is on but the layout is locked
- **THEN** nothing is installed until the layout is unlocked (checked every minute)

#### Scenario: Update fails
- **WHEN** downloading or installing fails
- **THEN** the panel says so with a "Download manually" link, and the hard block state is restored

#### Scenario: Manual check
- **WHEN** the user clicks "Check for updates"
- **THEN** the panel is shown if there is an update, otherwise "Up to date" or "Check failed"

#### Scenario: Release without updater files
- **WHEN** the latest release has no `latest.json` (or the check fails)
- **THEN** the app falls back to the GitHub API and shows a link to the release page, which
  opens in the default browser

### Requirement: What's new
On the first start after updating from an earlier version, the settings panel SHALL open
and show "Updated to vX.Y.Z" with that release's notes, once. A fresh install SHALL NOT show it.

#### Scenario: After an update
- **WHEN** the app starts as 1.4.0 and last ran as 1.3.0
- **THEN** the settings open with "Updated to v1.4.0" and the 1.4.0 notes; the next start does not show it

### Requirement: Release notes come from the changelog
The release body and the update notes SHALL be the `## [X.Y.Z]` section of `CHANGELOG.md`. The
release build SHALL fail if that section is missing, if the tag doesn't match the app version,
or if update signing isn't configured. Notes SHALL be rendered as plain text (headings, lists,
paragraphs), never as HTML.

#### Scenario: Missing changelog entry
- **WHEN** a tag `v1.4.0` is pushed without a `## [1.4.0]` section
- **THEN** the release workflow fails before building

### Requirement: Settings window lifecycle
Closing the settings window SHALL hide it, not destroy it.

#### Scenario: Close and reopen
- **WHEN** the user closes the settings window and opens it again
- **THEN** it appears immediately with its current state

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

### Requirement: Diagnostics log
The app SHALL write a small log of its decisions (placement, lock changes, rules, hotkey, updates) to
`app.log` in its config folder, keep it under about 2 MB, and never log keystrokes or window titles.
The settings panel SHALL open that folder.

#### Scenario: Log grows
- **WHEN** app.log reaches 1 MB
- **THEN** it is renamed to app.log.1 (replacing the old one) and a new app.log is started
