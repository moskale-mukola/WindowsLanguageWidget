# settings Specification

## Purpose
User preferences, editable live from the settings panel and persisted across restarts.

## Requirements

### Requirement: Settings fields and defaults
The system SHALL persist these settings with these defaults: `scale` 1.0, `opacity` 100,
`radius` 16, `bg_color` "1E1E1E", `always_on_top` true, `pos_x` 1000, `pos_y` 400,
`layout_locked` false, `pos_locked` false, `show_lock`/`show_pin`/`show_settings` true,
`theme` "default", `custom_css` "", `block_hotkeys` false, `auto_update` true,
`last_version` "" (the version that last ran; kept by reset), `lock_lang` "" (current layout),
`game_rules` [] (kept by reset), `lock_hotkey` "Ctrl+Alt+L", `hide_fullscreen` false.

#### Scenario: Missing or extra fields in the file
- **WHEN** the settings file lacks some fields or contains unknown ones
- **THEN** missing fields take their defaults, unknown ones are ignored, and nothing fails

#### Scenario: Corrupt file
- **WHEN** the settings file is not valid JSON
- **THEN** all defaults are used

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

#### Scenario: Dragging a slider
- **WHEN** the user drags a slider through many values
- **THEN** the widget follows every value, but the settings file is written once the changes
  have stopped for about 300 ms, and any change that is still pending is written on exit

### Requirement: Themes
Selecting a theme SHALL apply its preset background color, radius and opacity. The sliders
SHALL still be adjustable afterwards. Themes: default, win11-light, win11-dark, minimal, futuristic.

#### Scenario: Pick Minimal
- **WHEN** the user selects "Minimal"
- **THEN** the color becomes 000000, the radius 6 and the opacity 55

### Requirement: Reset
"Reset to defaults" SHALL restore the defaults but keep the position, pin state and lock state.

#### Scenario: Reset while locked
- **WHEN** the layout is locked and the user resets
- **THEN** the appearance returns to the defaults, the widget stays where it is, and it stays locked

### Requirement: Interface language
The settings panel SHALL be available in English and Ukrainian. The choice SHALL be stored
locally and default to English.

#### Scenario: Switch to Ukrainian
- **WHEN** the user picks "Українська"
- **THEN** all panel labels are shown in Ukrainian immediately, and after a restart
