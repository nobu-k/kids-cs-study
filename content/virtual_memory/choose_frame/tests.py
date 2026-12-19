def check(used: list[bool], hand: int, expected: tuple[int, list[bool]]) -> None:
    check_equal(f"choose_frame({used}, {hand})", choose_frame(used, hand), expected)


def test_one_second_chance():
    check([True, True, False, False], 1, (2, [True, False, False, False]))


def test_not_used():
    check([True, False, True], 1, (1, [True, False, True]))


def test_around_the_end():
    check([False, True, True], 1, (0, [False, False, False]))


def test_all_are_used():
    check([True, True, True], 2, (2, [False, False, False]))
