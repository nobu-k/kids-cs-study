TABLE = {0: 4, 1: 1, 2: 9}


def check(address: int, expected: int | None) -> None:
    check_equal(f"translate({TABLE}, {address})", translate(TABLE, address), expected)


def test_each_page():
    check(207, 907)
    check(5, 405)
    check(150, 150)


def test_the_ends_of_a_page():
    check(200, 900)
    check(299, 999)


def test_page_fault():
    check(300, None)
    check(12345, None)
