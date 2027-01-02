# Device Shells: Adding a Model and Drawing Its Skin

This guide explains how a new model's device shell is added and drawn: the
requirements the reference photo in `res/` must satisfy, the skin module
conventions, the text legibility rules, and the acceptance gate — a
device-normalised MAE below 17 plus a visual match with the reference photo.

## Overview

Every shell is **code-drawn**: raster primitives and pre-rasterized glyphs on
a shared 1086×1448 source canvas (`SOURCE_WIDTH`/`SOURCE_HEIGHT` in
`crates/wqxemu-ui/src/lib.rs`), no image assets. Each model gets its own
module under `crates/wqxemu-ui/src/code_skin/`, so changes to one device skin
cannot affect another. Landscape shells are aspect-fitted inside the canvas;
portrait shells fill it.

**A new model must never use a photo backdrop.** A shell that merely shows the
photograph cannot highlight pressed keys consistently, cannot be restyled, and
defeats the point of the comparison workflow below. Even the "drawn over the
photo" style is not accepted — draw everything with primitives.

Drawing spaces differ between the sister projects: WQXEmu draws every shell on
one shared 1086×1448 canvas, which backs the shared `pc_keypad` module and the
`SZ_*` glyph-size constants, while BBKEmu draws each shell in its own
reference photo's pixel space, which keeps its two photo backdrops 1:1. The
choice is internal and invisible to acceptance: the MAE comparison normalises
both sides to their device boxes, so it never depends on the drawing space.

## The reference photo: `res/<MODEL>.png`

The photo is the ground truth every shell is measured and scored against, and
the comparison script treats it as the normalisation frame. One file per
model, named like the uppercase model name (`res/NC1020.png`,
`res/PC505.png`); the comparison script also falls back to a case-insensitive
name match.

### Source photo requirements

Take or pick a straight-on product photo:

- the whole device is inside the frame, nothing clipped;
- no perspective tilt and no rotation — parallel device edges must stay
  parallel in the image;
- even lighting, no harsh highlights or coloured casts;
- silk-screen labels legible: the skin's key layout, colours and printed text
  are all measured from this photo, so a blurry label is unfixable later.

### Normalisation contract

Before the photo is committed, normalise it:

- **RGBA PNG.** The device silhouette is opaque, everything else fully
  transparent.
- **Tight crop.** Every image edge touches at least one opaque pixel — no
  margins around the silhouette.
- **Binary, shadow-free alpha.** A pixel is device when alpha > 16 and
  background otherwise. Drop shadows and halos must not survive in the alpha
  channel or as dark pixels outside the silhouette.
- **Natural orientation**, upright, with the panel glass unobstructed.

The test `device_box_aspect_matches_the_reference_photo` in
`crates/wqxemu-ui/src/lib.rs` enforces the contract: it checks every
normalised photo is tightly cropped and keeps every model's declared device
box within 1.5% of the photo's aspect ratio and anchored to the drawn shell.

## Declare the device box

Every model's silhouette is declared in `code_skin::device_rect`
(`crates/wqxemu-ui/src/code_skin/mod.rs`), a `match` over `MachineModel`
returning the `Rect` that hugs the drawn shell. This rectangle is the crop the
comparison canvas maps, so it must match the reference photo's silhouette.
Add one arm for the new model.

## Draw the skin

### Module structure

One file per model, e.g. `code_skin/pc110.rs`:

- a header comment describing the body and where the coordinates were
  measured;
- colour and geometry constants measured on the reference photo (key grids as
  `COLUMNS`/`ROWS` arrays, per-element centres, colour palette);
- `key_region(def: &KeyDef) -> Option<Rect>` mapping the key layout's
  `drow`/`dcol` (display row 0–5, column 0–9) to the clickable rectangle;
- `draw(canvas, screen, layout)` painting the shell, the panel glass, the
  captions and then every key from the layout.

Register the module in `code_skin/mod.rs`: add `mod <model>;` and a match arm
`MachineModel::<Model> => <model>::draw(canvas, screen, layout)` in
`code_skin::render`. The model id must also exist in `MachineModel`
(`wqxemu-core`) and the `SkinSpec` table in `wqxemu-ui/src/lib.rs`.

Shared vocabulary: `Canvas` primitives (`rounded_rect`, `ellipse`,
`ellipse_vgrad`, `poly`, `line`, `text`, `text_centered`, `barrel` for hinge
cylinders), the `pc_keypad` module for the standard PC-series keypad, and the
size constants `SZ_SMALL`…`SZ_LOGO` for the glyph table. Reuse them; a shape
drawn by hand-rolled pixel loops is hard to review and easy to break.

### Measure, never guess

All geometry and colours come from the reference photo, not from eyeballing:

- sample colour regions (cap faces, bezel, deck, hinge barrels) and fit
  gradients to them; flat colours read as plastic on shaded bodies;
- build a coordinate grid over the photo to locate key centres, rows and
  printed text baselines;
- check the render against the photo region by region (crop both, diff them)
  instead of staring at the full sheet.

Keep analysis scratch work in `tmp/work/` (gitignored); commit only the skin
module and the reference photo.

### Key regions and input

`key_region` must return a rectangle for every visible layout key. The
rectangle is the clickable area, so it must cover the printed cap and must not
overlap a neighbouring key's rectangle. The tests
`every_visible_layout_key_can_be_clicked` and `every_layout_keycap_is_drawn`
fail when a layout key has no region or an undrawn cap.

### Text legibility rules

These are hard requirements, checked on the comparison sheet at the default
window size:

- **Every legend must be clearly readable.** Enough contrast against its cap
  face, and large enough that the glyph does not dissolve at 600-pixel window
  height. If a legend looks thin, use `text_centered_bold` rather than a
  bigger size that overflows the cap.
- **Text must never overlap text.** A key's main label, its small suffix and
  any superscript sit in their own area; neighbouring keys' legends never
  touch. A raised superscript reserves its horizontal space instead of
  drawing over the base glyph.
- **Small print beside keys** (function labels above rows, side captions,
  brand marks) keeps at least a pixel of clear space from key outlines and
  other captions. If space is tight, shrink the text or move it; never let it
  collide.
- **Text stays inside its key.** A legend wider than its cap spills onto the
  deck and both breaks the look and makes the printed positions ambiguous.

## Acceptance: MAE below 17 and a visual match

A shell is accepted when **both** hold:

1. **MAE < 17** on the device-normalised comparison canvas, and
2. **Visual parity** — at a glance the render matches the reference photo:
   silhouette, hinge, panel glass position and size, key grid, brand marks
   and every silk-screen label.

### Measure the MAE

Pass the built emulator to the comparison script (Pillow and NumPy required);
it auto-detects the smallest `--scale` giving a device box of about 1200
pixels for each model, renders blank-shell PNGs into `tmp/work/render`, writes
the sheets into `tmp/work/shell-compare`, and prints every MAE:

```sh
cargo build --workspace --release
python scripts/gen-shell-compare.py --emulator target/release/wqx-emu.exe PC505
```

Omit the model id to score every `res/*.png` at once (with a summary line);
`--render-dir` and `--out-dir` default to `tmp/work/render` and
`tmp/work/shell-compare`. You can also render manually at a chosen `--scale`
and omit `--emulator` to score existing PNGs:

```sh
wqx-emu --model pc505 --shell-only --scale 10 --screenshot tmp/work/render/PC505.png
python scripts/gen-shell-compare.py PC505
```

The score is the mean absolute RGB error over a 1200-pixel-high canvas whose
width follows the reference box's aspect ratio: the reference is cropped to
its alpha bounding box and fills the canvas; the render is cropped to its
non-background bounding box and contained, never stretched. The sheet header
and terminal print the same value; `--height` only resizes the displayed
panels.

### If the MAE is 17 or above

Do not nudge pixels at random — measure where the error lives:

- split the canvas into a coarse grid and rank the blocks by error;
- crop the worst blocks from photo and render side by side and compare;
- typical causes: wrong hue on large surfaces, a hinge band drawn too bright,
  key rows off by a few pixels, missing printed marks, or a mispositioned
  glass.

Fix the measured cause, re-render, re-score. Iterate until the score drops
below 17; every iteration is cheap (one capture plus one script run).

### Before opening the PR

Run the CI commands exactly as `.github/workflows/ci.yml` does:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --release
cargo test --workspace
```

Run them with `--all-targets`: a bare `cargo clippy -p wqxemu-ui` skips the
tests, which is where shell-specific lints usually surface. Relevant tests
include `code_skin_renders_every_model_at_desktop_size`,
`every_visible_layout_key_can_be_clicked`, `every_layout_keycap_is_drawn`,
`code_skin_paints_most_of_the_canvas`, `pressed_key_feedback_is_visible` and
`device_box_aspect_matches_the_reference_photo`.

## Checklist for a new model

1. Obtain a straight-on product photo; normalise it (tight crop, binary
   shadow-free alpha) and commit it as `res/<MODEL>.png`.
2. Add the model to `MachineModel` and the `SkinSpec` table.
3. Create `crates/wqxemu-ui/src/code_skin/<model>.rs` with `key_region` and
   `draw`; declare the silhouette in `code_skin::device_rect`.
4. Register it in `code_skin::render`.
5. Draw from measurements; make every layout key clickable.
6. Run the comparison script with `--emulator`, iterate until MAE < 17 and
   the sheet reads as a visual match.
7. Verify every legend and caption is readable and non-overlapping.
8. Run the four CI commands; commit the skin and the reference photo.
