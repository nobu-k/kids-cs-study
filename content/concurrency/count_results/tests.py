def test_only_two_results_are_possible():
    check_equal("the results", sorted(count_results()), [1, 2])


def test_how_often():
    # Only if one thread does everything before the other one begins, the result is right.
    check_equal("count_results()", dict(count_results()), {1: 18, 2: 2})
