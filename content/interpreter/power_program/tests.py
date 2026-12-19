def check(base: int, n: int) -> None:
    output = run(f"{power_program()} print power({base}, {n})")
    check_equal(f"the output of: print power({base}, {n})", output, [base**n])


def test_small_powers():
    check(2, 10)
    check(3, 4)
    check(10, 3)


def test_zero_and_one():
    check(5, 0)
    check(5, 1)


def test_a_large_power():
    check(2, 62)
