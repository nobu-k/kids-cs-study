WAITS_FOR = {0: 1, 1: 2, 2: 0, 3: 4, 5: 1, 6: 3}


def check(program: int, expected: bool) -> None:
    check_equal(f"is_stuck({WAITS_FOR}, {program})", is_stuck(WAITS_FOR, program), expected)


def test_in_the_circle():
    check(0, True)
    check(2, True)


def test_waiting_for_the_circle():
    check(5, True)


def test_somebody_will_finish():
    check(3, False)
    check(6, False)


def test_a_program_that_can_work():
    check(4, False)
