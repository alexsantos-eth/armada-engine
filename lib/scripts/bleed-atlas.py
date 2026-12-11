#!/usr/bin/env python3
"""Spreads each sprite's edge colour into the transparent pixels around it, in place.

    bleed-atlas.py <atlas.png> [rings]

The packer leaves the empty texels of the atlas black (0, 0, 0, 0). The GPU filters the texture
linearly, so a sprite's edge pixels blend with those black texels and every silhouette gets a
dark fringe: along the joins of the ground blocks it reads as a thin black line. Each empty
pixel next to a drawn one takes the mean colour of its drawn neighbours (ring by ring) and keeps
alpha 0, so nothing new is drawn and the fringe filters to the sprite's own colour."""
import sys

import numpy as np
from PIL import Image


def bleed(pixels, rings):
    """`pixels` (RGBA, uint8) with `rings` rings of edge colour spread into its alpha-0 pixels."""
    colour = pixels[..., :3].astype(np.float32)
    drawn = pixels[..., 3] > 0
    known = drawn.copy()
    for _ in range(rings):
        total = np.zeros_like(colour)
        count = np.zeros(known.shape, np.float32)
        weighted = colour * known[..., None]
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if dy == 0 and dx == 0:
                    continue
                total += np.roll(np.roll(weighted, dy, 0), dx, 1)
                count += np.roll(np.roll(known, dy, 0), dx, 1)
        fill = ~known & (count > 0)
        colour[fill] = total[fill] / count[fill, None]
        known |= fill
    out = pixels.copy()
    out[..., :3] = np.where(drawn[..., None], pixels[..., :3], colour.round().astype(np.uint8))
    return out


def main():
    target = sys.argv[1]
    rings = int(sys.argv[2]) if len(sys.argv) > 2 else 2
    image = Image.open(target).convert("RGBA")
    Image.fromarray(bleed(np.asarray(image), rings), "RGBA").save(target, optimize=True)
    print("Atlas edges bled: %s (%d rings)" % (target, rings))


if __name__ == "__main__":
    main()
