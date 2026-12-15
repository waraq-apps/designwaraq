# DesignWaraq app icon

**A calico cat wearing a polka-dot scarf**, as an engraving-style head-and-shoulders portrait in the
Waraq Apps' owl-template framing: a full-bleed colour field, the cat in three-quarter view, its
shoulders running off the bottom edge.

## Palette

Exactly three colours:

| Colour | Hex | Used for |
|---|---|---|
| Ink | `#0b0b0c` | Line work and contour |
| Paper | `#efe9dc` | The figure (the cat and its scarf) |
| DesignWaraq green (app colour) | `#7bb51c` | The full-bleed background field |

## Geometry

A 512 × 512 viewBox, clipped to a rounded square with `rx=112`. Windows and Linux use the full tile. The
macOS icons (`.icns`, `designwaraq-macos-512.png`) sit on Apple's grid: an 824/1024 body with a
transparent margin.

## Provenance

The owner drew the cat in Waraq. `designwaraq.svg` is traced from the drawing at 2048 px and
`designwaraq-small.svg` at 1024 px.

## Files

| File | Use |
|---|---|
| `designwaraq.svg` | Canonical artwork (about 680 KB) |
| `designwaraq-small.svg` | Lighter vector (about 350 KB); also `hicolor/scalable` |
| `designwaraq-1024.png` | 1024 px render of the full tile |
| `designwaraq-macos-512.png` | Runtime Dock icon on macOS (embedded by `apps/designwaraq`) |
| `designwaraq.icns` | macOS bundle icon (`CFBundleIconFile`) |
| `designwaraq.ico` | Windows exe icon, 16–256 px (embedded by `apps/designwaraq/build.rs`) |
| `hicolor/<size>/apps/com.waraqapps.designwaraq.png` | Linux icon theme, 16–512 px; the 256 px one is also the runtime window icon on Windows and Linux |
| `hicolor/scalable/apps/com.waraqapps.designwaraq.svg` | Linux scalable icon |
| `LICENSE.txt` | MIT OR Apache-2.0 |

The app ID is `com.waraqapps.designwaraq`. It's used for the hicolor icon names, the Wayland app ID and
`packaging/linux/com.waraqapps.designwaraq.desktop`.

## Regenerate

Edit `designwaraq.svg` (or `designwaraq-small.svg`), then run `packaging/icons.sh`. It needs `resvg`, and
`iconutil` for the `.icns` (macOS only). It packs the `.ico` with `cargo xtask ico`.

## Nightly channel

`designwaraq-nightly.png`, `-1024.png`, `.ico` and `.icns` are the Launcher Nightly's icons. They keep
the artwork, alpha and Mac padding unchanged and change only the background field, from the app
green `#7bb51c` to the deeper `#26400f`; there is no letter badge or crescent, and the app and the
Launcher identify the channel in text. The 1024 master is derived from the native 1024 tile onto
Apple's 824/1024 grid, never upscaled from 256. Hashes, the palette-fit method and the container
members are in [`nightly-provenance.json`](nightly-provenance.json); the stable files are not
recoloured. `build.rs` embeds `designwaraq-nightly.ico` into a nightly `designwaraq.exe`, and the
nightly bundle uses `designwaraq-nightly.icns`.

Windows: `designwaraq.ico` (16, 20, 24, 32, 40, 48, 64, 128, 256) and `designwaraq-windows-256.png` (the runtime window icon) are the same artwork with its empty transparent margin trimmed (about 1% left) and scaled evenly into the box; the 16 px frame is the original hand-tuned one (`packaging/windows-icon-trim.py`). The other platforms keep the untrimmed tile.
