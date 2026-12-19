def check(numbers: list[int], low: int, high: int) -> None:
    what = f"partition({numbers}, {low}, {high})"
    pivot = numbers[(low + high) // 2]
    result = list(numbers)
    answer = partition(result, low, high)
    smaller = sum(number < pivot for number in numbers[low:high])
    equal = numbers[low:high].count(pivot)
    check_equal(what, answer, (low + smaller, low + smaller + equal))
    start, end = answer
    check_equal(f"{what} changes the list to {result}. The same numbers", sorted(result), sorted(numbers))
    groups = [number < pivot for number in result[low:start]]
    groups += [number == pivot for number in result[start:end]]
    groups += [number > pivot for number in result[end:high]]
    check_equal(f"{what} changes the list to {result}. The groups are right", all(groups), True)
    outside = result[:low] + result[high:]
    check_equal(f"{what}: the other numbers", outside, numbers[:low] + numbers[high:])


def test_the_example():
    check([5, 2, 9, 5, 1, 7, 5], 0, 7)


def test_no_equal_numbers():
    check([3, 1, 4, 2, 5], 0, 5)


def test_only_equal_numbers():
    check([6, 6, 6, 6], 0, 4)


def test_the_pivot_is_the_smallest_or_largest():
    check([4, 5, 1, 3, 2], 0, 5)
    check([4, 5, 9, 3, 2], 0, 5)


def test_one_number():
    check([7], 0, 1)


def test_a_part_of_the_list():
    check([9, 1, 8, 3, 5, 2, 7, 0, 4], 2, 7)


def test_many_numbers():
    check(many_numbers(30, 6), 0, 30)
