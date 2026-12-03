#!/usr/bin/env python3
"""Sample the six Print gradient fixtures at fixed angles and radii at 96 DPI."""

import argparse
import csv
import hashlib
import math
from pathlib import Path
import statistics
import sys
import tempfile

import pypdfium2
from PIL import Image
from visual_sweep_pdf import rasterize


# Independent radial Print geometry, rounded to 96 DPI. The paired HWPX
# changes only the gradient type and keeps these cells and requested centers.
CELLS = [
    (240, 240, 0.5, 0.5),
    (320, 160, 0.5, 0.5),
    (160, 320, 0.5, 0.5),
    (320, 160, 0.0, 0.5),
    (320, 160, 1.0, 0.5),
    (320, 160, 0.5, 0.0),
]
LEFT, TOP = 81, 96


def points(cell):
    width, height, center_x, center_y = cell
    cx = LEFT + width * center_x
    cy = TOP + height * center_y
    # For edge origins take the nearest inside patch, clear of the cell border.
    yield ("center", 0, int(max(LEFT + 3, min(LEFT + width - 4, cx))),
           int(max(TOP + 3, min(TOP + height - 4, cy))))
    # The inner 1/8 ring intersects the printed "RADIAL n" text on pages
    # 1–3. Both rings below clear those labels, including horizontal rays.
    short_side = min(width, height)
    for radius in (short_side // 4, 3 * short_side // 8):
        for angle in range(0, 360, 45):
            x = round(cx + radius * math.cos(math.radians(angle)))
            y = round(cy + radius * math.sin(math.radians(angle)))
            if LEFT + 3 <= x < LEFT + width - 3 and TOP + 3 <= y < TOP + height - 3:
                yield (angle, radius, x, y)


def rgb(image, x, y):
    pixels = [image.getpixel((x + dx, y + dy)) for dy in (-1, 0, 1) for dx in (-1, 0, 1)]
    return tuple(statistics.median(channel) for channel in zip(*pixels))


def hex_rgb(color):
    return "#{:02x}{:02x}{:02x}".format(*color)


def measure(pdf, candidates):
    with pypdfium2.PdfDocument(pdf) as document:
        if len(document) != len(CELLS):
            raise ValueError("the gradient fixture must have six pages")
    with pdf.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    rows = []
    with tempfile.TemporaryDirectory() as directory:
        prefix = Path(directory) / "print"
        rasterize(pdf, 96, prefix)
        for page, cell in enumerate(CELLS, start=1):
            with Image.open(prefix.parent / f"{prefix.name}-{page:03d}.png") as image:
                reference = image.convert("RGB")
            # These fixtures are A4 portrait. A different page size changes the
            # relationship between the recorded Print geometry and sampled pixels.
            if abs(reference.width - 794) > 1 or abs(reference.height - 1123) > 1:
                raise ValueError(f"unexpected Print size on page {page}: {reference.size}")
            candidate = None
            if candidates:
                with Image.open(candidates[page - 1]) as image:
                    if any(abs(a - b) > 1 for a, b in zip(image.size, reference.size)):
                        raise ValueError(f"candidate page {page} has size {image.size}, expected {reference.size}")
                    rgba = image.convert("RGBA")
                    candidate = Image.new("RGB", rgba.size, "white")
                    candidate.paste(rgba, mask=rgba.getchannel("A"))
            for angle, radius, x, y in points(cell):
                color = rgb(reference, x, y)
                sample = rgb(candidate, x, y) if candidate else None
                rows.append([digest, page, angle, radius, x, y, hex_rgb(color),
                             hex_rgb(sample) if sample else "",
                             max(abs(a - b) for a, b in zip(color, sample)) if sample else ""])
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pdf", type=Path, help="six-page Hancom Print PDF for the fixture")
    parser.add_argument("--candidate", type=Path, nargs=6, metavar="PNG",
                        help="six Print PNGs at 96 DPI, in page order")
    args = parser.parse_args()
    try:
        rows = measure(args.pdf.resolve(), args.candidate)
    except (OSError, ValueError, RuntimeError, pypdfium2.PdfiumError) as error:
        parser.exit(1, f"{error}\n")
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow(["pdf_sha256", "page", "clockwise_degrees", "radius_px", "x_px", "y_px",
                     "print_rgb", "candidate_rgb", "max_channel_difference"])
    writer.writerows(rows)


if __name__ == "__main__":
    main()
