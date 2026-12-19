def check(address: int, bits: int, expected: tuple[int, int]) -> None:
    check_equal(f"split_address({address}, {bits})", split_address(address, bits), expected)


def test_the_example():
    check(8195, 12, (2, 3))


def test_the_first_page():
    check(100, 12, (0, 100))
    check(0, 12, (0, 0))


def test_the_end_of_a_page():
    check(4095, 12, (0, 4095))
    check(4096, 12, (1, 0))


def test_tiny_pages():
    check(13, 2, (3, 1))
