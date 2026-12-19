def check(rows: list[str], expected: int) -> None:
    check_equal(f"count_islands({rows})", count_islands(rows), expected)


def test_one_cell():
    check(["..", ".#"], 1)


def test_only_water():
    check(["...", "..."], 0)


def test_only_land():
    check(["###", "###"], 1)


def test_corners_do_not_connect():
    check(["#.#", ".#.", "#.#"], 5)


def test_the_example():
    check(["##...#", "#...##", "...#..", ".#.#.."], 4)


def test_islands_with_bays():
    check(["#.#", "#.#", "###"], 1)
    check(["#####", "#...#", "#.#.#", "#...#", "#####"], 2)


def test_a_very_long_island():
    width = 61
    rows = []
    for y in range(101):
        bridge = width - 1 if y % 4 == 1 else 0
        rows.append("#" * width if y % 2 == 0 else "." * bridge + "#" + "." * (width - 1 - bridge))
    check_equal("the islands on a map with one very long island", count_islands(rows), 1)
