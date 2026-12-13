## ADDED Requirements

### Requirement: Lock hotkey
The user SHALL be able to toggle the lock with a global hotkey (default Ctrl+Alt+L), change it, or turn
it off.

#### Scenario: Toggle in a game
- **WHEN** the user presses the hotkey while a game is active
- **THEN** the lock toggles exactly like the widget button, and the game keeps focus

#### Scenario: Hotkey taken
- **WHEN** another app already registered the combination
- **THEN** the settings panel says the hotkey could not be registered
