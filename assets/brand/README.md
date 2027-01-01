<p align="center"><img src="doc-banner.jpg" alt="Credits (XCR) — shield mark over vertical ∀ cryptographic and mathematical streams" width="100%" /></p>

# Credits brand assets

The Credits logo is the **shield mark**. It is a two-layer shield carrying the Credits symbol, the Double-Bar V, in white, on a transparent background. The outer shield runs from `#1888b8` (top) to `#094d8e` (bottom) and carries a subtle inset keyline rim (`#ffffff` 24% → `#4aa8de` 78%) so the lower edge stays cleanly defined (≥ 3:1 contrast) on Smoked Gunmetal (`#0c0e11`). The inner shield runs the other way, from `#0b5eaa` (top) to `#2090c1` (bottom). The same artwork is the app icon, the favicon and the ticker icon that exchanges and wallets show next to XCR. The rules are in [`docs/DESIGN.md`](../../docs/DESIGN.md) §2.

| File | What it's for |
|---|---|
| `credits-mark.svg` | The full mark (64 px and up). Full height and stretched 1.2025× sideways, so the shield fills the square like the circular coin icons beside it (a circle crop trims its shoulders). |
| `credits-mark-small.svg` | Genuine optical cut for 48 px and below: fuller shield shoulders, roomier inner shield, +24% thicker Double-Bar V strokes, and a heavier rim keyline so it stays sharp at 16–32 px (favicons, headers, tray and ticker icons). |
| `credits-wordmark-horizontal.svg` | Official horizontal lockup (shield mark + `Credits` wordmark in `currentColor`, plus `-dark.svg` with `#edf0f5` text for dark-surface `<img>` embeds). |
| `credits-wordmark-stacked.svg` | Official stacked lockup (shield mark over `Credits` wordmark in `currentColor`, plus `-dark.svg` with `#edf0f5` text for dark-surface `<img>` embeds). |
| `credit-symbol.svg` | The Double-Bar V on its own, for text and one-colour uses (it is the currency symbol, not the logo). Same geometry as in the mark. |
| `tokens.json` | Machine-readable W3C Design Tokens file covering Mist Pewter (light), Smoked Gunmetal (dark), brand gradient, semantic status tokens, typography, spacing, and radii. |
| `app-icon-ios.svg` | iPhone app icon: full-bleed and opaque, as the App Store requires. iOS rounds the corners. |
| `app-icon-android-foreground.svg` | Android adaptive-icon foreground (108 dp at 4×). The shield stays inside the 66 dp safe circle. Background layer: solid `#0d2634` (dark teal). |
| `github-avatar.svg` | The mark on Smoked Gunmetal (`#0c0e11`), 1024 × 1024: the avatar of the xcr-org GitHub organisation. |
| `github-social-preview.svg` | The mark on Smoked Gunmetal (`#0c0e11`), 1280 × 640: the repository's social preview, shown when a link to it is shared. |
| `png/` | PNG exports, made by `render/`. |
| `render/` | A small Rust tool (its own workspace, using `resvg`) that renders the SVGs above to `png/`. |

## PNG sizes

`png/credits-<size>.png`, square with a transparent background:

- **16, 24, 32, 48** from `credits-mark-small.svg`: favicons, tray icons and ticker icons in tables.
- **64, 96, 128, 200, 256, 512, 1024** from `credits-mark.svg`. 200 and 256 are the sizes coin directories and exchanges usually ask for in a listing application; 512 and 1024 are for press and high-density screens.
- `symbol-16.png` to `symbol-256.png`: the symbol alone, in brand blue.
- `app-icon-ios-1024.png` and `app-icon-android-foreground-432.png` for the store builds.
- `github-avatar-1024.png` and `github-social-preview-1280.png` for GitHub. Neither can be set through the API: upload them in the organisation's and the repository's settings.

The desktop app's window and taskbar icon is `png/credits-256.png`, embedded by `crates/xcr-desktop/src/theme_qr.rs`. The websites use `web/shared/logo.svg` (a copy of `credits-mark-small.svg`) as their header logo and favicon, and `web/shared/logo-full.svg` (a copy of `credits-mark.svg`) for large placements. The xcr-credits.org brand page offers the mark, the small mark, the lockups, the symbol, `tokens.json`, and the PNGs as downloads.

## Regenerating the PNGs

After changing an SVG:

```
cd assets/brand/render
cargo run --release
```

Then copy the changed files to where they're used: `web/shared/logo.svg` (`credits-mark-small.svg`) and `web/shared/logo-full.svg` (`credits-mark.svg`). Then rebuild xcr-credits.org (see `web/org/README.md`), which copies the brand kit downloads.

## Using the mark

- Don't recolour, stretch, rotate, add drop-shadows or extra outlines to, or crop it.
- Leave clear space of at least a quarter of its width on every side.
- It works on both Mist Pewter (`#e6e9ef`) and Smoked Gunmetal (`#0c0e11`), where the built-in inset rim keyline preserves ≥ 3:1 edge definition around the lower outer shield.
- The trademark policy is [`TRADEMARK.md`](../../TRADEMARK.md).
