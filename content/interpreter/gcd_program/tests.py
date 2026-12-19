def check(a: int, b: int, expected: int) -> None:
    state = state_with(a=a, b=b)
    run_block(parse(gcd_program()), state)
    check_equal(f"the output of your program for a = {a} and b = {b}", state.output, [expected])


def test_the_example():
    check(48, 18, 6)


def test_the_smaller_one_first():
    check(18, 48, 6)


def test_no_common_divisor():
    check(35, 12, 1)


def test_equal_numbers():
    check(7, 7, 7)


def test_large_numbers():
    check(1071 * 1000, 462 * 1000, 21000)
