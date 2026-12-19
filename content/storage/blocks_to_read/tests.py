def check(blocks: list[tuple[int, int]], low: int, high: int, expected: list[int]) -> None:
    what = f"blocks_to_read({blocks}, {low}, {high})"
    check_equal(what, blocks_to_read(blocks, low, high), expected)


def test_the_example():
    check([(1, 120), (119, 310), (305, 490), (488, 700)], 300, 350, [1, 2])


def test_exactly_at_the_border():
    check([(1, 10), (11, 20), (21, 30)], 10, 11, [0, 1])


def test_inside_of_one_block():
    check([(1, 100), (101, 200)], 50, 60, [0])


def test_nothing_fits():
    check([(1, 10), (30, 40)], 15, 20, [])


def test_not_sorted():
    check([(1, 900), (3, 950), (2, 800)], 850, 999, [0, 1])
