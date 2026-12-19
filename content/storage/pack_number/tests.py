def check(number: int, expected: list[int]) -> None:
    check_equal(f"pack_number({number})", pack_number(number), expected)


def test_one_byte():
    check(5, [5])
    check(0, [0])
    check(127, [127])


def test_two_bytes():
    check(300, [172, 2])
    check(128, [128, 1])
    check(16383, [255, 127])


def test_three_bytes():
    check(16384, [128, 128, 1])
    check(1000000, [192, 132, 61])
