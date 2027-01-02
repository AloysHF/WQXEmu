#!/usr/bin/env python3
"""Build side-by-side REF / CODE RENDER comparison sheets for drawn device shells.

For each model id the reference photo in res/<MODEL>.png is composited on the
window background and aspect-fitted (contain, centred) into the 1086x1448 skin
canvas, matching the coordinate space the code skin is drawn in. The render
comes from --render-dir (notice-off code-rendered skin PNGs), resized to the
same canvas; MAE is the mean absolute RGB error over that fixed canvas, so the
measurement is independent of the render's pixel resolution. The sheet is
written to --out-dir with the MAE in the header.

Run from the repository root, e.g.:
    python scripts/gen-shell-compare.py --render-dir tmp/work/render pc505
    python scripts/gen-shell-compare.py --render-dir tmp/work/render --height 2000
"""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
REF_BG = (240, 240, 240)
PAGE_BG = (245, 246, 248)
INK = (32, 36, 43)
CANVAS_W = 1086
CANVAS_H = 1448
HEADER_H = 44
PANEL_H = 1000
GAP = 16


def find_font():
    for path in (
        r"C:\Windows\Fonts\verdana.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/System/Library/Fonts/Supplemental/Verdana.ttf",
    ):
        if Path(path).exists():
            return path
    return None


def find_image(directory, model):
    """Find <MODEL>.png case-insensitively; return the first exact-case match."""
    exact = directory / f"{model}.png"
    if exact.exists():
        return exact
    target = f"{model}.png".lower()
    for path in sorted(directory.glob("*.png")):
        if path.name.lower() == target:
            return path
    return None


def reference_canvas(res_path):
    """Composite the RGBA reference on REF_BG and aspect-fit into the skin canvas."""
    ref = Image.open(res_path).convert("RGBA")
    base = Image.new("RGBA", ref.size, REF_BG + (255,))
    comp = Image.alpha_composite(base, ref).convert("RGB")
    comp.thumbnail((CANVAS_W, CANVAS_H), Image.LANCZOS)
    canvas = Image.new("RGB", (CANVAS_W, CANVAS_H), REF_BG)
    canvas.paste(comp, ((CANVAS_W - comp.size[0]) // 2, (CANVAS_H - comp.size[1]) // 2))
    return canvas


def build(model, res_dir, render_dir, out_dir, height):
    res_path = find_image(res_dir, model)
    render_path = find_image(render_dir, model)
    if res_path is None:
        raise FileNotFoundError(f"missing reference image for {model} in {res_dir}")
    if render_path is None:
        raise FileNotFoundError(f"missing render image for {model} in {render_dir}")

    ref = reference_canvas(res_path)
    render = Image.open(render_path).convert("RGB").resize((CANVAS_W, CANVAS_H), Image.LANCZOS)

    mae = float(
        np.abs(
            np.asarray(ref, dtype=np.float32) - np.asarray(render, dtype=np.float32)
        ).mean()
    )
    width = round(CANVAS_W / CANVAS_H * height)
    ref_disp = ref.resize((width, height), Image.LANCZOS)
    render_disp = render.resize((width, height), Image.LANCZOS)

    page = Image.new("RGB", (width * 2 + GAP, HEADER_H + height), PAGE_BG)
    page.paste(ref_disp, (0, HEADER_H))
    page.paste(Image.new("RGB", (GAP, height), (255, 255, 255)), (width, HEADER_H))
    page.paste(render_disp, (width + GAP, HEADER_H))

    font_path = find_font()
    font = (
        ImageFont.truetype(font_path, 21)
        if font_path
        else ImageFont.load_default(size=21)
    )
    draw = ImageDraw.Draw(page)
    draw.text((13, 9), f"{model.upper()}  REF (res)", font=font, fill=INK)
    draw.text(
        (width + GAP + 13, 9),
        f"CODE RENDER  |  MAE {mae:.2f}",
        font=font,
        fill=INK,
    )

    out_dir.mkdir(parents=True, exist_ok=True)
    out_path = out_dir / f"{model.upper()}.png"
    page.save(out_path)
    print(f"{model.upper()}: MAE {mae:.2f} -> {out_path} ({page.width}x{page.height})")
    return mae


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "models",
        nargs="*",
        help="model ids such as PC505 or pc505 (default: every render matching a res image)",
    )
    parser.add_argument(
        "--res-dir",
        type=Path,
        default=ROOT / "res",
        help="reference photo directory (default: res/)",
    )
    parser.add_argument(
        "--render-dir",
        type=Path,
        required=True,
        help="directory with notice-off code-rendered <MODEL>.png images",
    )
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=ROOT / "tmp/work/shell-compare",
        help="directory for the generated comparison sheets",
    )
    parser.add_argument(
        "--height",
        type=int,
        default=PANEL_H,
        help=f"panel height in pixels (default: {PANEL_H})",
    )
    args = parser.parse_args()

    models = args.models or sorted(
        path.stem.upper()
        for path in args.render_dir.glob("*.png")
        if find_image(args.res_dir, path.stem) is not None
    )
    if not models:
        parser.error(f"no matching <MODEL>.png found in {args.render_dir} and {args.res_dir}")
    for model in models:
        build(model, args.res_dir, args.render_dir, args.out_dir, args.height)


if __name__ == "__main__":
    main()
