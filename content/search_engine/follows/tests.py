def check(first: list[int], second: list[int], expected: list[int]) -> None:
    check_equal(f"follows({first}, {second})", follows(first, second), expected)


def test_new_york():
    check([1, 4], [2], [1])


def test_several_times():
    check([0, 5, 9], [1, 3, 10], [0, 9])


def test_in_the_wrong_order():
    check([2], [1], [])


def test_not_next_to_each_other():
    check([1], [3], [])


def test_the_same_word_twice():
    check([3, 4, 5], [3, 4, 5], [3, 4])
