def test_both_locks_are_used():
    for source, target in ((0, 1), (1, 0)):
        steps = transfer_steps(source, target)
        expected = [("lock", 0), ("lock", 1), ("unlock", 0), ("unlock", 1)]
        check_equal(f"the sorted steps of transfer_steps({source}, {target})", sorted(steps), expected)


def test_the_smaller_one_first():
    check_equal("transfer_steps(1, 0)[:2]", transfer_steps(1, 0)[:2], [("lock", 0), ("lock", 1)])


def test_no_deadlock_in_any_order():
    programs = [transfer_steps(0, 1), transfer_steps(1, 0)]
    for order in all_orders(4, 4):
        check_equal(f"has_deadlock(programs, {order})", has_deadlock(programs, order), False)
