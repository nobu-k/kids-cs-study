def test_three_numbers():
    check_equal("total([4, 8, 1])", total([4, 8, 1]), 13)


def test_one_number():
    check_equal("total([5])", total([5]), 5)


def test_no_numbers():
    check_equal("total([])", total([]), 0)


def test_negative_numbers():
    check_equal("total([3, -5])", total([3, -5]), -2)
