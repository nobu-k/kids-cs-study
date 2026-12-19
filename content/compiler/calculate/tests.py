def test_one_number():
    check_equal("calculate([('push', 7)])", calculate([("push", 7)]), 7)


def test_the_example():
    code = [("push", 2), ("push", 3), ("calculate", "+"), ("push", 4), ("calculate", "*")]
    check_equal("(2 + 3) * 4", calculate(code), 20)


def test_the_order_matters():
    code = [("push", 10), ("push", 4), ("calculate", "-")]
    check_equal("10 - 4", calculate(code), 6)


def test_three_values_on_the_stack():
    code = [("push", 20), ("push", 2), ("push", 3), ("calculate", "*"), ("calculate", "-")]
    check_equal("20 - 2 * 3", calculate(code), 14)
