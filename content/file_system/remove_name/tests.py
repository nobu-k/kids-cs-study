def check(counts: dict[int, int], file: int, expected: dict[int, int]) -> None:
    check_equal(f"remove_name({counts}, {file})", remove_name(counts, file), expected)


def test_another_name_is_left():
    check({9: 2, 12: 1}, 9, {9: 1, 12: 1})


def test_the_last_name():
    check({9: 2, 12: 1}, 12, {9: 2})


def test_the_last_file():
    check({5: 1}, 5, {})
