# SidePanel

A column that shows and hides at one side of the window: takes, agents, details.

- Fixed width in whole rem (22rem for lists, 30rem for details), `panel` background.
- Heading with the title in `title` and an `IconButton` `chevrons-right` to hide it. In each row, `space_0_35` between the name and its status (see "Primary and secondary text" in the guide).
- Opening or closing only changes the width: 220 ms, `cubic-bezier(.2,.9,.2,1)`. The content keeps its width so the text does not reflow.
- A header button (Lucide `panel-right`) shows it again.

Code: `fx_shell::SidePanel`
