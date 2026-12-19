def check(first: list[int], second: list[int], expected: int) -> None:
    check_equal(f"visited_both({first}, {second})", visited_both(first, second), expected)


def test_some_in_both():
    check([7, 3, 12, 5], [5, 8, 7], 2)


def test_nobody_in_both():
    check([1, 2], [3, 4], 0)


def test_the_same_visitors():
    check([1, 2, 3], [3, 1, 2], 3)


def test_an_empty_concert():
    check([], [1, 2], 0)
    check([1, 2], [], 0)


def two_concerts(visitors: int) -> int:
    """Half of the visitors of the first concert come again."""
    return visited_both(range_list(0, visitors), range_list(visitors // 2, visitors))


def range_list(start: int, count: int) -> list[int]:
    return list(range(start, start + count))


def test_a_festival():
    check_finishes("visitors", [1000, 2000, 4000, 8000, 1000000], two_concerts, 500000)
