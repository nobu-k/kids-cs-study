def check(source, target, expected):
    towers = [[3, 2], [1], []]
    what = f"can_move({towers}, {source}, {target})"
    check_equal(what, can_move(towers, source, target), expected)


def test_an_empty_target():
    check(0, 2, True)
    check(1, 2, True)


def test_an_empty_source():
    check(2, 0, False)
    check(2, 1, False)


def test_a_larger_disk_below():
    check(1, 0, True)


def test_a_smaller_disk_below():
    check(0, 1, False)
