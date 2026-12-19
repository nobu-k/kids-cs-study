def test_one_step_each():
    check_equal("sorted(all_orders(1, 1))", sorted(all_orders(1, 1)), [[0, 1], [1, 0]])


def test_two_steps_each():
    expected = [[0, 0, 1, 1], [0, 1, 0, 1], [0, 1, 1, 0], [1, 0, 0, 1], [1, 0, 1, 0], [1, 1, 0, 0]]
    check_equal("sorted(all_orders(2, 2))", sorted(all_orders(2, 2)), expected)


def test_a_single_thread():
    check_equal("all_orders(3, 0)", all_orders(3, 0), [[0, 0, 0]])


def test_the_number_grows_fast():
    check_equal("len(all_orders(3, 3))", len(all_orders(3, 3)), 20)
    check_equal("len(all_orders(6, 6))", len(all_orders(6, 6)), 924)
