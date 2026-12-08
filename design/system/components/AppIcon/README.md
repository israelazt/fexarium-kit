# AppIcon

The Windows app icon: a dark tile with rounded corners and the logo in white and mint.

- Files: `icons/<app>-icon.svg` (large), `icons/<app>-icon-compact.svg` (16 to 32px), `-1024.png` and `.ico` for the executable.
- An `icon_tile` (#0A121A) tile in both themes, with `app_icon` corners (rx 113 of 512; 92 in the compact one). It is the family's only rounded shape, and it lives outside the interface.
- The logo is optically centred. The compact version puts a larger compact logo inside the tile.
- Used for the executable, the taskbar, the tray and the installer. Inside the app there is no tile: only the `Logo`.

Code: none. It is a brand asset of each app, not a component.
