def check(a: int, b: int, expected: int) -> None:
    c = computer_with([a, b])
    stopped = c.run(equal_program())
    check_equal(f"the program stops for {a} and {b}", stopped, True)
    check_equal(f"the output for {a} and {b}", c.output, [expected])


def test_equal_numbers():
    check(5, 5, 1)
    check(0, 0, 1)


def test_different_numbers():
    check(5, 6, 0)
    check(7, 0, 0)
    check(-5, 5, 0)
