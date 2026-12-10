# Listing icon

The marketplace listing icon is the epher mark from `https://epher.org`, not a
new drawing. The mark is the product's face (it already appears in the site
header, the favicon and the docs), and epher.org maintains it in three variants.
Redrawing an Obsidian-flavoured "e" would put two different logos on the same
product, so the icon here is a rasterisation of the upstream artwork, byte for
byte.

`docs/listing/draft-listing.md` §2 records the decision;
upyesp/obsidian-epher#5 is the work.

## Files

| File                 | Size    | What it is                                          |
| -------------------- | ------- | --------------------------------------------------- |
| `epher-icon.svg`     | 1176 B  | Upstream source, copied unchanged (provenance)       |
| `epher-icon-512.png` | 19165 B | 512×512 upload for the Edit-listing form             |
| `epher-icon-128.png` | 4328 B  | 128×128 preview, for lists that render small         |

All three are 8-bit RGBA PNG at 72 dpi with a transparent surround: the rounded
tile (`rx=96` at 512) is the only opaque region, so the corners are transparent
rather than white. The glyph's bounding box sits 42 px from the left/right tile
edge and 57 px from the top/bottom, i.e. centred, never clipped.

The plugin repo carries the same three files at `docs/listing/icon/`, where
`tests/icon.test.ts` asserts the committed PNGs are square, RGBA, non-blank
(read as a decoded bitmap, not just a file size), with alpha 0 at all four
corners and alpha 255 at the centre. The two directories are byte-identical;
`shasum -a 256` over both copies is the check. This directory is the copy the
listing draft and the upload notes refer to; the engine repo has no test that
reads it.

## Provenance

- Source: <https://epher.org/icon.svg>, sha256
  `12ba52a1d4f200f3b1191323921a1fdfb1e7b45c73696193368eb7b0b45a697f`,
  `viewBox="0 0 512 512"`, tile `#1c1c1e`, glyph `#fcfcfc`.
- Upstream variants (all three fetched 2026-12-10, none modified):
  - `icon.svg` (1176 B): **the one uploaded**, dark tile, light glyph. This
    is also the site favicon.
  - `icon-light.svg` (974 B): light tile `#f5f5f7`, dark glyph `#1c1c1e`, for
    dark theme headers where a dark tile would disappear.
  - `icon-plain.svg` (939 B): transparent background, white glyph, for dark
    surfaces where a tile would fight the background.
- Uploaded variant: **`icon.svg`** (standard dark tile). The marketplace shows
  one icon on a light chrome, which is exactly the case the dark tile is drawn
  for; the light and plain variants exist for surfaces we do not control here.
- Rasterised bytes, sha256:
  - `epher-icon-512.png`:
    `7288e94cfdae6fab6f36fc7c91e5372137de1bbed9500aebd6c326bd2dd9a0a0`
  - `epher-icon-128.png`:
    `496cfbe8622a651c10c8b05805244fa8ef9f4d538d007755b42a2c9eb942312f`
- Both PNGs are reproducible from the committed SVG with no network:

  ```sh
  cd docs/listing/assets
  rsvg-convert -w 512 -h 512 -o epher-icon-512.png epher-icon.svg
  rsvg-convert -w 128 -h 128 -o epher-icon-128.png epher-icon.svg
  ```

  Rasteriser: librsvg `rsvg-convert` 2.63.4 (cairo 1.18.6), on macOS arm64.
  `magick` renders the same SVG with a different antialiaser (0.33 % of pixels
  differ, all on glyph edges); rsvg is the reference output because it matches
  the browser, which is what the source SVG was drawn against.

## Notes for the upload (#9)

- Format: PNG is what the form's file picker takes; SVG is the site's format,
  not the directory's. 512×512 is the primary size, 128×128 kept for surfaces
  that render the icon small.
- No build step reads this directory: the PNGs exist only for the manual
  upload, so they are not in `dist/` or the release assets.
- The counter (the hole inside the "e") in `icon.svg` and `icon-light.svg` is
  painted in the tile colour, not cut out with `fill-rule="evenodd"`; only
  `icon-plain.svg` uses a true hole. If a future surface ever puts the standard
  variant on a background other than its own tile, the counter would show as a
  dark patch, so transparent-background use is what `icon-plain.svg` is for.
