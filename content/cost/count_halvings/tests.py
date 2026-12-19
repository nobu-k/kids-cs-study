def check(n: int, expected: int) -> None:
    check_equal(f"count_halvings({n})", count_halvings(n), expected)


def test_eight():
    check(8, 3)


def test_one():
    check(1, 0)


def test_round_down():
    check(3, 1)
    check(7, 2)
    check(9, 3)


def test_a_thousand():
    check(1000, 9)


def test_twice_as_much_is_one_more():
    check(2000, 10)
    check(4000, 11)


def test_a_billion():
    check(1000000000, 29)
