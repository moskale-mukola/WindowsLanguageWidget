## ADDED Requirements

### Requirement: Hide in fullscreen (optional)
When "Hide in fullscreen apps" is on (off by default), the widget SHALL hide while the active window
covers its entire monitor, and SHALL show again when it does not. The desktop SHALL not count.

#### Scenario: Fullscreen game
- **WHEN** the option is on and a fullscreen game is active
- **THEN** the widget is hidden, and it reappears after Alt+Tab to a normal window
