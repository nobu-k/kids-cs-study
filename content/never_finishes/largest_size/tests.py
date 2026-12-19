SECOND = 1000000000


def square(n: int) -> int:
    return n * n


def power_of_two(n: int) -> int:
    return 2**n


def factorial(n: int) -> int:
    return 1 if n == 0 else n * factorial(n - 1)


def check(name: str, steps_for: Callable[[int], int], limit: int, expected: int) -> None:
    check_equal(f"the largest n for {name} and {limit} steps", largest_size(steps_for, limit), expected)


def test_exactly_the_limit():
    check("n²", square, 100, 10)


def test_between_two_sizes():
    check("n²", square, 99, 9)
    check("n²", square, 120, 10)


def test_even_one_element_is_too_much():
    check("n²", square, 0, 0)
    check("2ⁿ", power_of_two, 1, 0)


def test_quadratic():
    check("n²", square, SECOND, 31622)
    check("n²", square, 1000 * SECOND, 1000000)


def test_exponential():
    check("2ⁿ", power_of_two, SECOND, 29)
    check("2ⁿ", power_of_two, 1000 * SECOND, 39)


def test_factorial():
    check("n!", factorial, SECOND, 12)
    check("n!", factorial, 1000 * SECOND, 14)
