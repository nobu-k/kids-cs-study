def check(numbers: list[int], wanted: int, expected: int | None) -> None:
    check_equal(f"linear_search({numbers}, {wanted})", linear_search(numbers, wanted), expected)


def test_find_a_number():
    check([7, 2, 9, 5], 9, 2)


def test_the_first_and_the_last_number():
    check([7, 2, 9, 5], 7, 0)
    check([7, 2, 9, 5], 5, 3)


def test_the_first_of_equal_numbers():
    check([7, 2, 9, 2], 2, 1)


def test_a_missing_number():
    check([7, 2, 9, 5], 4, None)


def test_an_empty_list():
    check([], 1, None)
