def check(order: list[int], expected: int) -> None:
    check_equal(f"run_order({order})", run_order(order), expected)


def test_one_after_the_other():
    check([0, 0, 0, 1, 1, 1], 2)
    check([1, 1, 1, 0, 0, 0], 2)


def test_taking_turns():
    check([0, 1, 0, 1, 0, 1], 1)


def test_an_interruption():
    # Thread 1 does everything while thread 0 is between add and write.
    check([0, 0, 1, 1, 1, 0], 1)


def test_a_single_thread():
    check([0, 0, 0], 1)
