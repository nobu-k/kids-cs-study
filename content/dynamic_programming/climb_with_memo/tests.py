def check(steps: int, expected: int) -> None:
    check_equal(f"climb_with_memo({steps}, {{}})", climb_with_memo(steps, {}), expected)


def test_the_smallest_staircases():
    check(0, 1)
    check(1, 1)
    check(2, 2)


def test_more_steps():
    check(5, 8)
    check(10, 89)


def test_an_answer_that_is_known():
    memo = {3: 3, 4: 5}
    check_equal("climb_with_memo(5, {3: 3, 4: 5})", climb_with_memo(5, memo), 8)


def test_90_steps():
    check_finishes("steps", [16, 20, 24, 27, 90], lambda steps: climb_with_memo(steps, {}), 4660046610375530309)
