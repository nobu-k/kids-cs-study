def check(numbers: list[int], total: int, expected: list[list[int]]) -> None:
    check_equal(f"choose_numbers({numbers}, {total})", choose_numbers(numbers, total), expected)


def test_a_single_number():
    check([5], 5, [[5]])


def test_the_example():
    check([1, 2, 3, 4], 5, [[1, 4], [2, 3]])


def test_different_lengths():
    check([1, 2, 3, 6], 6, [[1, 2, 3], [6]])


def test_no_way():
    check([2, 4, 6], 5, [])
