# Change: hide fullscreen

## Why
The always-on-top widget can cover game UI in fullscreen.

## What Changes
- New setting `hide_fullscreen` (default off). While on, the widget hides when the active window covers its whole monitor (except the desktop), and shows again otherwise.

## Impact
- Specs: widget-window
- Release: 1.4.0
