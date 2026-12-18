"""Six color tiles in the wildlife region of the shared material atlas."""
PREY_NAMES = ("gazelle", "zebra", "warthog", "buffalo", "giraffe", "elephant")
PREY_MARGIN = 16
PREY = {
    name: (16 + 340 * (i % 3), 1040 + 512 * (i // 3), 308, 480)
    for i, name in enumerate(PREY_NAMES)
}
