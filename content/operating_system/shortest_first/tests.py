def test_three_programs():
    check_equal("shortest_first([5, 1, 2])", shortest_first([5, 1, 2]), [1, 2, 0])


def test_equal_durations():
    check_equal("shortest_first([3, 2, 3, 2])", shortest_first([3, 2, 3, 2]), [1, 3, 0, 2])


def test_the_programs_are_ready_sooner():
    durations = [9, 1, 7, 2, 4]
    ordered = [durations[program] for program in shortest_first(durations)]
    check_equal("the sum of the times in the order of the queue", sum(finish_times(durations)), 78)
    check_equal("the sum of the times with the shortest first", sum(finish_times(ordered)), 48)
