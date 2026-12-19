def test_the_example():
    memory = {1: [2], 2: [3], 3: [], 4: [3]}
    counts = {1: 1, 2: 1, 3: 2, 4: 1}
    release(memory, counts, 1)
    check_equal("the memory after release of 1", memory, {3: [], 4: [3]})
    check_equal("the count of 3", counts[3], 1)


def test_somebody_still_needs_it():
    memory = {1: [], 2: [1]}
    counts = {1: 2, 2: 1}
    release(memory, counts, 1)
    check_equal("the memory after release of 1", memory, {1: [], 2: [1]})
    check_equal("the count of 1", counts[1], 1)


def test_a_circle_is_never_removed():
    # A variable refers to 1, and 1 and 2 refer to each other.
    memory = {1: [2], 2: [1]}
    counts = {1: 2, 2: 1}
    release(memory, counts, 1)
    check_equal("the memory after release of 1", memory, {1: [2], 2: [1]})
