"""Pixel rectangles in the shared runtime atlas; authoring UVs stay editable."""
from prey_atlas import PREY

SIZE = 4096
SURFACES = (0, 0, 2048, 1024)
LIONS = {
    "hero-basecolor": (0, 2048, 2048, 2048),
    "king-basecolor": (2048, 2048, 2048, 2048),
    "hero-face": (2064, 16, 1536, 1536),
    "hero-eyes": (2064, 1584, 256, 256),
    "king-eyes": (2368, 1584, 256, 256),
}
WILDLIFE = {
    "hyena": (1040, 1040, 992, 992),
}
LIONESS = {
    "lioness-head": (3648, 16, 416, 1536),
    "lioness-coat": (2704, 1584, 1344, 448),
}
TILES = LIONS | WILDLIFE | LIONESS | PREY


def remap(uv, rect):
    x, y, width, height = rect
    u, v = uv
    return ((x + u * width) / SIZE, 1 - (y + (1 - v) * height) / SIZE)
