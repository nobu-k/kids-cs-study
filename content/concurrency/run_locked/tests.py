def check(order: list[int]) -> None:
    check_equal(f"run_locked({order})", run_locked(order), 2)


def test_taking_turns():
    check([0, 1])


def test_one_after_the_other():
    check([0, 0, 0, 0, 0, 1, 1, 1, 1, 1])


def test_every_order():
    for order in all_orders(5, 5):
        check(order)
