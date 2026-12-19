def check(
    towers: list[list[int]], source: int, target: int, after: list[list[int]], moved: bool
) -> None:
    what = f"after moving from {source} to {target}"
    before = str(towers)
    result = move_disk(towers, source, target)
    check_equal(f"the towers {before} {what}", towers, after)
    check_equal("the returned value", result, moved)


def test_to_an_empty_peg():
    check([[3, 2, 1], [], []], 0, 2, [[3, 2], [], [1]], True)


def test_to_a_larger_disk():
    check([[3], [2], [1]], 2, 1, [[3], [2, 1], []], True)


def test_to_a_smaller_disk():
    check([[3, 2], [], [1]], 0, 2, [[3, 2], [], [1]], False)


def test_no_disk_to_move():
    check([[2, 1], [], []], 1, 2, [[2, 1], [], []], False)
