def check(previous: list[int], capacity: int, weight: int, value: int, expected: int) -> None:
    what = f"best_with_item({previous}, {capacity}, {weight}, {value})"
    check_equal(what, best_with_item(previous, capacity, weight, value), expected)


LAMP_AND_RADIO = [0, 2, 2, 5, 7, 7]


def test_taking_the_clock_is_better():
    check(LAMP_AND_RADIO, 5, 4, 6, 8)


def test_leaving_the_clock_is_better():
    check(LAMP_AND_RADIO, 4, 4, 6, 7)


def test_the_item_is_too_heavy():
    check(LAMP_AND_RADIO, 3, 4, 100, 5)


def test_the_first_item():
    check([0, 0, 0], 2, 1, 9, 9)


def test_an_item_without_weight():
    check([0, 2], 1, 0, 3, 5)
