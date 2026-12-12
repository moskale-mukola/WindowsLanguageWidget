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
