def test_a_picture_of_the_schedule():
    schedule = round_robin([9, 3, 14, 6], 3)
    rows = [["rgbo"[program] if program == row else "." for program in schedule] for row in range(4)]
    show_picture("Time goes from the left to the right. Each program has a row.", rows)
    check_equal("the length of the schedule", len(schedule), 32)


def test_the_example():
    check_equal("round_robin([5, 1, 2], 2)", round_robin([5, 1, 2], 2), [0, 0, 1, 2, 2, 0, 0, 0])


def test_a_long_slice():
    check_equal("round_robin([3, 2], 9)", round_robin([3, 2], 9), [0, 0, 0, 1, 1])


def test_one_unit_each():
    check_equal("round_robin([3, 2], 1)", round_robin([3, 2], 1), [0, 1, 0, 1, 0])
