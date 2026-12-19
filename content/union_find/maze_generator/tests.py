import random


def test_three_mazes():
    for width, height in ((10, 6), (20, 10), (30, 20)):
        walls = all_walls(width, height)
        shuffle(walls, random.randrange)
        maze = draw_maze(width, height, open_walls(width * height, walls))
        show_picture(f"A maze with {width} x {height} cells", maze)
    check_equal("the number of lines", len(maze), 41)


def test_nothing_is_lost():
    things = list(range(100))
    shuffle(things, random.randrange)
    check_equal("the elements, sorted again", sorted(things), list(range(100)))
    check_equal("Is the order still the same?", things == list(range(100)), False)


def test_every_order_is_equally_likely():
    roll = random.Random(1).randrange
    counts = {}
    for _ in range(30000):
        things = ["A", "B", "C"]
        shuffle(things, roll)
        order = "".join(things)
        counts[order] = counts.get(order, 0) + 1
    print("      " + "  ".join(f"{order}: {counts[order]}" for order in sorted(counts)))
    check_equal("the number of different orders", len(counts), 6)
    fair = all(4700 < count < 5300 for count in counts.values())
    check_equal("Does each order appear about 5000 times?", fair, True)


def test_short_lists():
    for things in ([], ["A"]):
        expected = list(things)
        shuffle(things, random.randrange)
        check_equal(f"{expected} after shuffle", things, expected)
