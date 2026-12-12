# layout-indicator Specification

## Purpose
Show the keyboard layout of the window the user is actually working in, not the widget's own layout.

## Requirements

### Requirement: Show the active window's layout
The system SHALL display the two-letter ISO-639 code (uppercase) of the keyboard layout of
the current external foreground window, and SHALL update it within about 100 ms of a change.

#### Scenario: Layout changes in the active app
- **WHEN** the user switches the active app's layout from English to Ukrainian
- **THEN** the widget shows `UK` instead of `EN`

#### Scenario: Switching between apps
- **WHEN** the user activates a different window that uses a different layout
- **THEN** the widget shows that window's layout

#### Scenario: Layout cannot be determined
- **WHEN** there is no foreground window, or its layout is unknown
- **THEN** the widget shows `--`

#### Scenario: Unknown language id
- **WHEN** Windows has no ISO-639 name for the layout's language id
- **THEN** the widget shows the language id as 4 hex digits

### Requirement: Ignore the app's own windows
The system SHALL NOT treat the widget or settings windows as the active app. When one of them
is in the foreground, it SHALL keep tracking the last external window.

#### Scenario: Settings panel opened
- **WHEN** the user opens and clicks the settings panel
- **THEN** the widget still shows the layout of the previously active app

### Requirement: Live updates while covered
The widget SHALL keep updating while other windows (for example a game) cover it.

#### Scenario: Widget behind a borderless game
- **WHEN** a borderless-windowed game covers the widget and the layout changes
- **THEN** the widget shows the new layout as soon as it becomes visible, without needing a click
