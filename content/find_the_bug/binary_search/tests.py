NUMBERS = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29]


def check(numbers: list[int], wanted: int, expected: int | None) -> None:
    check_equal(f"binary_search({numbers}, {wanted})", binary_search(numbers, wanted), expected)


def test_a_number_in_the_middle():
    check(NUMBERS, 13, 5)


def test_every_number():
    for index, number in enumerate(NUMBERS):
        check(NUMBERS, number, index)


def test_numbers_that_are_missing():
    for number in [1, 4, 30]:
        check(NUMBERS, number, None)


def test_an_empty_list():
    check([], 5, None)
