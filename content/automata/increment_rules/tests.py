def check(text: str, expected: str) -> None:
    check_equal(f"the tape that began with {text}", run_machine(increment_rules(), text), expected)


def test_the_last_digit_is_zero():
    check("100", "101")


def test_a_carry():
    check("1011", "1100")


def test_one_more_digit():
    check("111", "1000")


def test_many_numbers():
    for number in range(64):
        check(f"{number:b}", f"{number + 1:b}")
