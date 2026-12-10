#!/usr/bin/env python3
"""Draws the app icon: a rounded tile in the app's own background, with a
broadcast dot and two arcs in the app's accent blue.

The colours are the window's, taken from the theme the window draws itself in:
`rune::tok::theme(false).bg` is oklch(0.958 0.004 265), which is #F0F1F4, and
the mark is the accent the list selects a row with. A light tile also reads on a
dark taskbar, where a dark tile would disappear.

The shapes are drawn at 1024 px and scaled down, so every size has the same
proportions. Run it after changing a colour or a radius:

    python assets/icon/make_icon.py

It writes radio2000-256.png (what the window loads) and radio2000.ico (what a
Windows executable would embed) beside itself. It needs Pillow; that is a
drawing tool on the machine, not a build or run dependency of the app.
"""

from PIL import Image, ImageDraw

SIZE = 1024  # the master; every output is a scaled copy of this
RADIUS = 224
# The window's background (#F0F1F4), a touch lighter at the top for depth.
TOP = (243, 244, 247)
BOTTOM = (232, 234, 240)
MARK = (47, 111, 235)
DOT = 0.115  # of the master's width, the radius of the broadcast dot
ARCS = (0.30, 0.52)  # radii of the two arcs
STROKE = 0.135
SPAN = 58  # degrees either side of the dot's horizon


def master() -> Image.Image:
    image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    gradient = Image.new("RGBA", (SIZE, SIZE))
    pen = ImageDraw.Draw(gradient)
    for y in range(SIZE):
        t = y / (SIZE - 1)
        pen.line(
            [(0, y), (SIZE, y)],
            fill=tuple(round(TOP[i] + (BOTTOM[i] - TOP[i]) * t) for i in range(3)) + (255,),
        )
    mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, SIZE - 1, SIZE - 1), radius=RADIUS, fill=255)
    image.paste(gradient, (0, 0), mask)

    pen = ImageDraw.Draw(image)
    cx, cy = 0.30 * SIZE, 0.68 * SIZE
    dot = DOT * SIZE
    pen.ellipse((cx - dot, cy - dot, cx + dot, cy + dot), fill=MARK)
    for radius in ARCS:
        r = radius * SIZE
        pen.arc(
            (cx - r, cy - r, cx + r, cy + r),
            start=-SPAN,
            end=SPAN,
            fill=MARK,
            width=round(STROKE * SIZE),
        )
    return image


def main() -> None:
    image = master()
    image.resize((256, 256), Image.LANCZOS).save("radio2000-256.png")
    sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    image.save("radio2000.ico", sizes=sizes)


if __name__ == "__main__":
    main()
