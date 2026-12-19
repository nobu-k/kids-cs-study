def check(steps: int, expected: int) -> None:
    check_equal(f"climb_with_recursion({steps})", climb_with_recursion(steps), expected)


def test_three_steps():
    check(3, 3)


def test_the_smallest_staircases():
    check(0, 1)
    check(1, 1)
    check(2, 2)


def test_more_steps():
    check(5, 8)
    check(10, 89)
    check(20, 10946)
