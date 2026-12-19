def check(towers: list[list[int]], source: int, target: int, expected: bool) -> None:
    what = f"can_move({towers}, {source}, {target})"
    check_equal(what, can_move(towers, source, target), expected)


def test_an_empty_target():
    check([[3, 2], [1], []], 0, 2, True)
    check([[3, 2], [1], []], 1, 2, True)


def test_an_empty_source():
    check([[3, 2], [1], []], 2, 0, False)
    check([[3, 2], [1], []], 2, 1, False)


def test_a_larger_disk_below():
    check([[3, 2], [1], []], 1, 0, True)


def test_a_smaller_disk_below():
    check([[3, 2], [1], []], 0, 1, False)


def test_only_the_top_disks_matter():
    check([[3, 1], [2], []], 0, 1, True)
    check([[3, 1], [2], []], 1, 0, False)
