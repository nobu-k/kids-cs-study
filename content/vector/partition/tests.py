def check_partition(values: list[int], low: int, high: int) -> None:
    """Partitions a part of a vector with the given elements and checks the result."""
    v = vector_of(values)
    call = f"_partition({low}, {high}) of {values}"
    pivot = values[high - 1]
    position = v._partition(low, high)
    result = elements(v)
    smaller = [value for value in values[low:high] if value < pivot]
    check_equal(f"the result of {call}", position, low + len(smaller))
    check_equal(f"the pivot's position after {call}", result[position], pivot)
    check_equal(f"the elements left of the pivot after {call}, sorted", sorted(result[low:position]), sorted(smaller))
    check_equal(f"all elements after {call}, sorted", sorted(result), sorted(values))
    check_equal(f"the elements before {low} after {call}", result[:low], values[:low])
    check_equal(f"the elements from {high} on after {call}", result[high:], values[high:])


def test_partition_around_the_last_element():
    check_partition([7, 2, 9, 1, 5], 0, 5)


def test_partition_when_the_pivot_is_the_smallest():
    check_partition([7, 2, 9, 1], 0, 4)


def test_partition_when_the_pivot_is_the_largest():
    check_partition([7, 2, 1, 9], 0, 4)


def test_partition_with_equal_elements():
    check_partition([5, 2, 5, 9, 5], 0, 5)


def test_partition_one_element():
    check_partition([7], 0, 1)


def test_partition_only_a_part():
    check_partition([9, 8, 3, 1, 2, 0, 7], 1, 5)
