def check(number: int, name: str, expected: list[int]) -> None:
    check_equal(f"write_row({number}, {name!r})", write_row(number, name), expected)


def test_a_short_name():
    check(300, "Emma", [0, 0, 1, 44, 4, 69, 109, 109, 97])


def test_a_large_number():
    check(1000000, "Kokoro", [0, 15, 66, 64, 6, 75, 111, 107, 111, 114, 111])


def test_an_empty_name():
    check(7, "", [0, 0, 0, 7, 0])


def test_letters_with_two_bytes():
    check(5, "Čapek", [0, 0, 0, 5, 6, 196, 140, 97, 112, 101, 107])
