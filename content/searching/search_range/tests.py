def check(numbers: list[int], wanted: int, expected: int | None) -> None:
    check_equal(f"search({numbers}, {wanted})", search(numbers, wanted), expected)


def test_find_every_number():
    numbers = [1, 2, 4, 5, 7, 9, 12]
    for i in range(len(numbers)):
        check(numbers, numbers[i], i)


def test_an_even_number_of_numbers():
    numbers = [1, 2, 4, 5]
    for i in range(len(numbers)):
        check(numbers, numbers[i], i)


def test_one_of_equal_numbers():
    found = search([1, 3, 3, 3, 8], 3)
    check_equal("search([1, 3, 3, 3, 8], 3) in [1, 2, 3]", found in [1, 2, 3], True)


def test_missing_numbers():
    for wanted in [0, 3, 6, 13]:
        check([1, 2, 4, 5, 7, 9, 12], wanted, None)


def test_short_lists():
    check([], 1, None)
    check([8], 8, 0)
    check([8], 3, None)


def test_only_a_part_of_the_list():
    numbers = [1, 2, 4, 5, 7, 9, 12]
    check_equal(f"search_range({numbers}, 5, 2, 5)", search_range(numbers, 5, 2, 5), 3)
    check_equal(f"search_range({numbers}, 9, 2, 5)", search_range(numbers, 9, 2, 5), None)


def test_a_million_numbers():
    numbers = list(range(1000000))
    check_fast("Looking for 500 of a million numbers", lambda: [search(numbers, 1999 * i) for i in range(500)])
