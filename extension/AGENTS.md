# Browser extension guide

These rules add to the [root guide](../AGENTS.md).

The extensions that send URLs to Parabolic, for Chromium browsers and Firefox.

## Layout

- `chrome/` and `firefox/` are self-contained copies: each is zipped and published to its store as is, with no build step. Make every change in both.
- `background.js` handles the icon, context menu, shortcuts and Microsoft Stream capture, `utils.js` holds URL helpers, `youtube.js` adds the YouTube button and `options.html` / `options.js` are the settings page, styled by Franken UI's `core.min.css` from jsDelivr (pinned version, CSS only) with `theme.js` following the system theme.
- Chrome uses the `chrome` namespace and a service worker that loads `utils.js` with `importScripts`; Firefox uses `browser` and lists both scripts in its manifest.
- `resources/`: images and videos for the README and store listings.

## Links

- A link is the page or media URL with `https://` or `http://` replaced by `parabolic://`. `parabolic-core`'s `network::normalize_url` reads it back as `https://`. A bare `parabolic://` only opens the app.
- Chromium limits links to 2048 characters.
- Any website can open a `parabolic://` link, so never put cookies, credentials or options that change files into one.

## Changes

- Keep the two manifests on the same version and raise it for every release, with a matching entry at the top of the changelog in `README.md`.
- A new host permission makes browsers ask users to approve the update, so request only what a feature needs.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
