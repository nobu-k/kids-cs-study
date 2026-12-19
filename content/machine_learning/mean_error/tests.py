def test_the_example():
    check_close("mean_error([(1, 4), (2, 2)], 2, 1)", mean_error([(1, 4), (2, 2)], 2, 1), 5)


def test_a_perfect_line():
    check_close("mean_error([(0, 1), (1, 3), (5, 11)], 2, 1)", mean_error([(0, 1), (1, 3), (5, 11)], 2, 1), 0)


def test_errors_in_both_directions():
    check_close("mean_error([(0, 5), (0, -5)], 0, 0)", mean_error([(0, 5), (0, -5)], 0, 0), 25)
