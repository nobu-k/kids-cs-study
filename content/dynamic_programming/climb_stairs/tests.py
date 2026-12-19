def check(steps: int, expected: int) -> None:
    check_equal(f"climb_stairs({steps})", climb_stairs(steps), expected)


def test_three_steps():
    check(3, 3)


def test_the_smallest_staircases():
    check(0, 1)
    check(1, 1)
    check(2, 2)


def test_more_steps():
    check(5, 8)
    check(10, 89)


def test_so_many_that_recursion_is_too_slow():
    check(90, 4660046610375530309)
