## ADDED Requirements

### Requirement: Per-app rules
The user SHALL be able to add rules for apps by executable name. When a matching app becomes the active
window, its layout SHALL be switched to the rule's language and, if the rule locks, the layout SHALL be
locked. Leaving the app SHALL release a lock that a rule set, and SHALL NOT touch a lock the user set.

#### Scenario: Enter a game
- **WHEN** a rule `game.exe → EN, lock` exists and game.exe becomes the active window
- **THEN** its layout switches to EN and the layout is locked

#### Scenario: Leave the game
- **WHEN** the user switches from game.exe to a browser
- **THEN** the automatic lock is released and is not saved as the locked state

#### Scenario: Manual unlock inside the game
- **WHEN** the user unlocks while game.exe is active
- **THEN** it stays unlocked until the user leaves game.exe and comes back

#### Scenario: Switch only
- **WHEN** a rule has lock off
- **THEN** the language is switched once on entering the app and nothing is locked

#### Scenario: Our own windows
- **WHEN** the user clicks the widget or opens the settings while in the game
- **THEN** this does not count as leaving the game
