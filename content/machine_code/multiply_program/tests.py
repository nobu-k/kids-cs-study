def check(a: int, b: int) -> None:
    c = computer_with([a, b, 0, 1])
    stopped = c.run(multiply_program())
    check_equal(f"the program stops for {a} and {b}", stopped, True)
    check_equal(f"the result of {a} times {b}", c.memory[2], a * b)


def test_small_numbers():
    check(3, 4)
    check(1, 1)
    check(7, 2)


def test_zero():
    check(0, 5)
    check(5, 0)
    check(0, 0)


def test_larger_numbers():
    check(12, 12)
    check(25, 41)
