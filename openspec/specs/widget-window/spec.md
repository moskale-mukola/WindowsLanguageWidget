# widget-window Specification

## Purpose
A small, unobtrusive pill that never interferes with the game.

## Requirements

### Requirement: Never take keyboard focus
Clicking the widget SHALL NOT take keyboard focus from the active app. If the widget becomes
the foreground window anyway, the system SHALL give the foreground back to the last external window.

#### Scenario: Click the lock while in a game
- **WHEN** the user clicks the lock button while a game is active
- **THEN** the game keeps keyboard focus

### Requirement: Drag and pin
When not pinned, the widget SHALL be draggable by its background and the language label (not
by its buttons). The pin button SHALL toggle pinning. Position and pin state SHALL persist.

#### Scenario: Pinned
- **WHEN** the widget is pinned
- **THEN** dragging does nothing and the pin icon is filled with the accent color

#### Scenario: Position restored
- **WHEN** the user moves the widget and restarts the app
- **THEN** the widget appears at the new position

### Requirement: Always on an existing monitor
The system SHALL save the widget position only when the user finishes dragging it, and only
if the widget is then on a monitor. Moves made by the system (minimizing, monitors changing)
SHALL NOT be saved. At startup the system SHALL use the saved position only if it is on a
monitor that exists right now; otherwise it SHALL show the widget on the primary monitor and
keep the saved position. After a display change the widget SHALL return to its saved
position if that is on a monitor again, and otherwise it SHALL be moved onto a monitor if
it is off-screen. The widget SHALL NOT stay minimized.

#### Scenario: Saved position is off-screen
- **WHEN** settings.json holds a position that is on no monitor (for example -25600,-25600)
- **THEN** the widget starts visible on the primary monitor

#### Scenario: Monitor not ready at logon
- **WHEN** the widget was on a secondary monitor and that monitor appears only after the app started
- **THEN** the widget first shows on the primary monitor and moves back to the secondary one when it appears

#### Scenario: Minimized by the system
- **WHEN** something minimizes the widget
- **THEN** it restores itself, and its saved position does not change

### Requirement: Appearance
The widget SHALL apply the settings scale, opacity, corner radius, background color, theme,
visible buttons and custom CSS, and SHALL resize its window to fit the content.

#### Scenario: Hide all small buttons
- **WHEN** the pin and settings buttons are both hidden
- **THEN** their column is hidden and the window shrinks to fit

### Requirement: Open settings
The gear button and a right-click on the widget SHALL open the settings panel.

#### Scenario: Right-click
- **WHEN** the user right-clicks the widget
- **THEN** the settings panel is shown and focused

### Requirement: Hide in fullscreen (optional)
When "Hide in fullscreen apps" is on (off by default), the widget SHALL hide while the active window
covers its entire monitor, and SHALL show again when it does not. The desktop SHALL not count.

#### Scenario: Fullscreen game
- **WHEN** the option is on and a fullscreen game is active
- **THEN** the widget is hidden, and it reappears after Alt+Tab to a normal window
