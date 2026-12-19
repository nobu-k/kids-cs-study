def test_six():
    check_equal("sum_up_to(6)", sum_up_to(6), 21)


def test_an_odd_number():
    check_equal("sum_up_to(5)", sum_up_to(5), 15)


def test_one():
    check_equal("sum_up_to(1)", sum_up_to(1), 1)


def test_zero():
    check_equal("sum_up_to(0)", sum_up_to(0), 0)


def test_the_exercise_of_gauss():
    check_equal("sum_up_to(100)", sum_up_to(100), 5050)


def test_a_number_with_18_digits():
    n = 123456789012345678
    check_equal(f"sum_up_to({n})", sum_up_to(n), 7620789376619418325712544388812681)
