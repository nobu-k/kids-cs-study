def check(directory: dict[int, dict[int, int]], address: int, expected: int | None) -> None:
    check_equal(f"walk({directory}, {address})", walk(directory, address), expected)


def test_the_first_table():
    check({0: {5: 7}}, 20483, 28675)


def test_the_second_table():
    check({0: {5: 7}, 1: {0: 3}}, 4194305, 12289)


def test_no_entry():
    check({0: {5: 7}}, 24576, None)


def test_no_table():
    check({0: {5: 7}}, 8388608, None)
