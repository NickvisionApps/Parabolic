# Resources guide

These rules add to the [root guide](../AGENTS.md).

## App icons

All front ends take their icon from here: Linux from the SVGs, Windows from the SVGs and `.ico`, macOS from `macos/*.icon`. The browser extensions keep rendered copies in `extension/*/icons`, so redraw those with them. The SVGs are the sources; render every PNG and ICO again and copy the changed layers into `macos/*.icon` after changing one.

- `org.nickvision.tubeconverter.svg`: one shape for every platform, a rounded square filled corner to corner with a diagonal red gradient, and a download arrow dropping into two parabolic curves, all in one pale pink. The curves stay above the `-devel` stripes.
- `-devel`: the same art with yellow and black diagonal stripes, used by prerelease builds.
- `-symbolic`: the arrow and one curve, in one colour on a 16×16 canvas, as filled paths.
- `org.nickvision.tubeconverter.png`: 256px, copied into the AppImage's AppDir root. Keep it: appimagetool makes the required `.DirIcon` only from a PNG or XPM, never the SVG, and linuxdeploy creates none.
- `.ico`: 16, 24, 32, 48, 64, 128 and 256.
- `macos/*.icon`: Icon Composer documents for macOS (`background`, `arrow` and, for prereleases, `stripes`), each with its own copy of the flat layer SVGs in `Assets/`. The layers have no rounded mask, bottom edge or shadow, because macOS adds its own. The Dark appearance swaps in `arrow-dark.svg` and `background-dark.svg`: a near-black background and an ember gradient arrow.

## Design

- One simple metaphor and no text. It must read at 16px.
- Straight-on view, with reds, oranges and yellows based on the [GNOME palette](https://developer.gnome.org/hig/reference/palette.html).
- The square is 103 of the 128px canvas, centred, with corner radius 23.2: the 824 square with radius 185.4 on macOS's 1024 canvas. These numbers come from community templates because [Apple's page](https://developer.apple.com/design/human-interface-guidelines/app-icons) gives none. The app icon SVGs crop that margin away with `viewBox="10.75 12.5 106.5 106.5"`, so rendered icons reach the edges.
- [GNOME](https://developer.gnome.org/hig/guidelines/app-icons.html): keep a darker bottom profile at most 4px tall, light from above and draw no shadow outside the silhouette.
- [Windows](https://learn.microsoft.com/windows/apps/design/iconography/app-icon-design): a simple silhouette, subtle gradients and a glyph with strong contrast on light and dark.
- Windows draws the SVG with Direct2D, so use only what [its SVG support](https://learn.microsoft.com/windows/win32/direct2d/svg-support) lists: no filters, masks, text or `<style>` elements.

## Changelog

`resources/CHANGELOG.md` is shown in What's New (`app::CHANGELOG`). Keep this layout and leave out empty sections:

- `## 🚀 Highlights`: a short paragraph on the release's biggest change.
- `## ✨ New`: each item is an action to try. A new setting says it is turned on and where (`by turning on DeArrow in Settings → Discovery`). Bundled tool updates go here, yt-dlp first.
- `## 💪 Improved`: each item starts with a title-case name and reads on as one phrase (`Proxy Support by using ...`).
- `## 🛠️ Fixed`: plain items naming what was broken, under `### 📥 Downloads` and `### 🔍 Discovery`.
- Never bold anything in a list item or put a colon after an item's name. Emojis go on headings only. Use plain words, and drop an item another line covers.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
