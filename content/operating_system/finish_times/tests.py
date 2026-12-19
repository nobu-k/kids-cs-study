def test_three_programs():
    check_equal("finish_times([5, 1, 2])", finish_times([5, 1, 2]), [5, 6, 8])


def test_one_program():
    check_equal("finish_times([4])", finish_times([4]), [4])


def test_no_programs():
    check_equal("finish_times([])", finish_times([]), [])
