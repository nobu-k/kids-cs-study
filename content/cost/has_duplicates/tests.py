def check(numbers: list[int], expected: bool) -> None:
    check_equal(f"has_duplicates({numbers})", has_duplicates(numbers), expected)


def test_the_example():
    check([7, 2, 9, 2], True)


def test_neighbors():
    check([4, 4, 1], True)


def test_the_first_and_the_last():
    check([5, 3, 8, 5], True)


def test_all_different():
    check([3, 1, 2], False)


def test_one_number():
    check([6], False)


def test_no_numbers():
    check([], False)
