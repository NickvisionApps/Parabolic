# Resources guide

These rules add to the [root guide](../AGENTS.md).

## App icons

All front ends take their icon from here: Linux from the SVGs, Windows from the SVGs and `.ico`, macOS from `macos/*.icon`. The browser extensions keep rendered copies in `extension/*/icons`, so redraw those with them. The SVGs are the sources; render every PNG and ICO again and copy the changed layers into `macos/*.icon` after changing one.

- `org.nickvision.tubeconverter.svg`: one shape for every platform, a rounded square with parabolic facets and a download arrow dropping into the old icon's flat slotted dish. The dish stays inside the dark area between the facets.
- `-small`: the same without the slots and with heavier lines, for renders of 32px and below (`.ico` and extension icons).
- `-devel`: the same art with yellow and black diagonal stripes, used by prerelease builds.
- `-symbolic`: the arrow and dish, with one slot a side, in one colour on a 16×16 canvas, as filled paths.
- `.ico`: 16, 24, 32, 48, 64, 128 and 256.
- `macos/*.icon`: Icon Composer documents for macOS (`background`, `arrow` and, for prereleases, `stripes`), each with its own copy of the flat layer SVGs in `Assets/`. The layers have no rounded mask, bottom edge or shadow, because macOS adds its own. The Dark appearance swaps in `arrow-dark.svg` and `background-dark.svg`: a near-black background with faint facets and an ember gradient arrow.

## Design

- One simple metaphor and no text. It must read at 16px.
- Straight-on view, with reds, oranges and yellows based on the [GNOME palette](https://developer.gnome.org/hig/reference/palette.html).
- The square is 103 of the 128px canvas, centred, with corner radius 23.2: the 824 square with radius 185.4 on macOS's 1024 canvas. These numbers come from community templates because [Apple's page](https://developer.apple.com/design/human-interface-guidelines/app-icons) gives none.
- [GNOME](https://developer.gnome.org/hig/guidelines/app-icons.html): leave a margin, keep a darker bottom profile at most 4px tall, light from above and draw no shadow outside the silhouette.
- [Windows](https://learn.microsoft.com/windows/apps/design/iconography/app-icon-design): a simple silhouette, subtle gradients and a glyph with strong contrast on light and dark.
- Windows draws the SVG with Direct2D, so use only what [its SVG support](https://learn.microsoft.com/windows/win32/direct2d/svg-support) lists: no filters, masks, text or `<style>` elements.
