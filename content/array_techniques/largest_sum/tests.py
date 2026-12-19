def check(numbers: list[int], expected: int) -> None:
    check_equal(f"largest_sum({numbers})", largest_sum(numbers), expected)


def test_in_the_middle():
    check([-2, 1, -3, 4, -1, 2, 1, -5, 4], 6)


def test_only_positive_numbers():
    check([3, 1, 2], 6)


def test_a_loss_that_is_worth_it():
    check([5, -2, 4], 7)


def test_a_loss_that_is_too_large():
    check([5, -9, 4], 5)


def test_at_the_end():
    check([2, -5, 3, 4], 7)


def test_only_negative_numbers():
    check([-5, -2, -8], -2)


def test_one_number():
    check([7], 7)


def test_many_numbers():
    numbers = [i * 7919 % 2001 - 1000 for i in range(10000)]
    check_fast("10000 numbers", lambda: largest_sum(numbers))
