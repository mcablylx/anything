# Anything app icon

The Anything icon is a blue rounded tile with a white letter "A", drawn as a simple SVG
(`anything.svg`). It is original artwork for this fork and is covered by the repository's
MIT OR Apache-2.0 license.

## Files

- `anything.svg` — master SVG, also used as the scalable hicolor icon.
- `anything-1024.png` — 1024 px render.
- `anything-nightly.svg` — purple variant for Nightly builds.
- `anything-nightly.png` / `anything-nightly.icns` / `anything-nightly.ico` — Nightly build icons.
- `anything.icns` — macOS bundle icon.
- `anything.ico` — Windows icon (16–256).
- `hicolor/<size>/apps/com.mcablylx.anything.png` — Linux icon theme (16–512).
- `trace.py` — inherited upstream tool for tracing the original raven artwork; retained for reference.

## Regenerate

Use any SVG renderer to export the master SVG at the sizes above. `packaging/icons.sh` documents
the upstream generation pipeline (it expects `resvg` and `iconutil`).
