# hotkey-hard-block Specification

## Purpose
An optional, stronger lock that stops the language switch from happening at all, so games
never see a layout-change event.

## Requirements

### Requirement: Opt-in
The hard block SHALL be off by default and SHALL be active only while the layout lock is on
AND the user has enabled "Hard-block layout switch while locked".

#### Scenario: Default install
- **WHEN** the user locks the layout without enabling the hard block
- **THEN** only the snap-back applies, and neither the registry nor the keyboard hook interferes

#### Scenario: Enabled and locked
- **WHEN** the hard block is enabled and the lock is on
- **THEN** the keyboard-hook layer and the registry layer are both active

### Requirement: Keyboard-hook layer
While active, when the second modifier of `Alt+Shift` or `Ctrl+Shift` (either order, left or
right keys) is pressed, the system SHALL inject a no-op key, so Windows does not recognize the
toggle combination. It SHALL NOT swallow the user's real key events and SHALL ignore injected events.

#### Scenario: Alt then Shift
- **WHEN** the user holds Alt and presses Shift while the hard block is active
- **THEN** a no-op key is injected and the game still receives Alt and Shift

#### Scenario: Unrelated combos
- **WHEN** the user presses Ctrl+Alt or a single modifier
- **THEN** nothing is injected

### Requirement: Registry layer
While active, the system SHALL set `Language Hotkey`, `Layout Hotkey` and `Hotkey` under
`HKCU\Keyboard Layout\Toggle` to `"3"` (no hotkey), creating the key if it is missing, and
SHALL apply the change immediately with `SPI_SETLANGTOGGLE`.

#### Scenario: Engage
- **WHEN** the hard block becomes active
- **THEN** `Alt+Shift` no longer switches the layout in any app, with no sign-out needed

### Requirement: Always restore the user's hotkeys
Before writing `"3"`, the system SHALL save the original values (including "did not exist")
to a backup file and register a `RunOnce` restore command shorter than 260 characters. The
originals SHALL be restored when the block turns off, when the app exits, at the next app start
after a crash, and at the next Windows logon through `RunOnce`.

#### Scenario: Unlock
- **WHEN** the hard block is active and the user unlocks
- **THEN** the original values are written back, values that did not exist are deleted, and the
  backup file and `RunOnce` entry are removed

#### Scenario: Crash while blocked
- **WHEN** the app was killed while the block was active and is started again
- **THEN** the original values are restored from the backup file before anything else

#### Scenario: Never started again
- **WHEN** the app was killed while the block was active and the user signs in again without starting it
- **THEN** Windows runs the `RunOnce` command, which restores the original values
