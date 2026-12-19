"""Golden Wilderness color grading for source UV maps at atlas assembly time.

The source paintings remain editable. Broad pigment corrections retain the
unfiltered fine-detail residual; species markings use luminance masks.
"""
import numpy as np
from PIL import Image, ImageFilter


def smooth(lo, hi, value):
    t = np.clip((value - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def grade(name, image):
    original = np.asarray(image.convert("RGB"), dtype=np.float32)
    radius = max(1.0, min(image.size) / 100)
    broad = np.asarray(image.filter(ImageFilter.GaussianBlur(radius)), dtype=np.float32)
    detail = original - broad
    luminance = broad @ np.array([.2126, .7152, .0722])
    result = broad.copy()
    if name in ("hero-basecolor", "king-basecolor"):
        # Lift the dark brown mane without lifting the black eye/nose pigment.
        brown = smooth(18, 42, luminance) * (1 - smooth(96, 148, luminance))
        brown *= smooth(5, 20, broad[..., 0] - broad[..., 2])
        result += brown[..., None] * [7, 5, 3]
    elif name.startswith("lioness-"):
        # Broad mottling is quieter; fine fur and dark facial landmarks remain.
        fur = smooth(65, 115, luminance)
        local = np.asarray(image.filter(ImageFilter.GaussianBlur(radius * 5)),
                           dtype=np.float32)
        result += (local - broad) * fur[..., None] * (
            .28 if name == "lioness-head" else .12)
        result += fur[..., None] * [2, 1, 0]
    elif name == "buffalo":
        shadow = 1 - smooth(66, 132, luminance)
        result += shadow[..., None] * [12, 10, 7]
    elif name == "elephant":
        local = np.asarray(image.filter(ImageFilter.GaussianBlur(radius * 4)),
                           dtype=np.float32)
        result += (local - broad) * .24
        # Reduce rosy ear pigment while retaining a warm grey skin base.
        rose = smooth(3, 15, broad[..., 0] - broad[..., 1])
        result += [1, 2, -2]
        result += rose[..., None] * [-2, 3, -1]
    elif name == "hyena":
        ground = smooth(75, 142, luminance)
        result += ground[..., None] * [5, 2, -3]
    elif name == "gazelle":
        gold = smooth(125, 168, luminance) * (
            1 - smooth(198, 226, luminance))
        local = np.asarray(image.filter(ImageFilter.GaussianBlur(radius * 4)),
                           dtype=np.float32)
        result += (local - broad) * gold[..., None] * .12
    elif name in ("zebra", "giraffe"):
        cream = smooth(165, 217, luminance)
        result += cream[..., None] * [2, 1, -2]
    elif name == "warthog":
        result += smooth(85, 140, luminance)[..., None] * [2, 1, 0]
    else:
        return image
    return Image.fromarray(np.uint8(np.clip(np.rint(result + detail), 0, 255)))
