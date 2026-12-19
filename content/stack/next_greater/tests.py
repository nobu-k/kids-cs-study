def check(numbers: list[int], expected: list[int | None]) -> None:
    check_equal(f"next_greater({numbers})", next_greater(numbers), expected)


def test_temperatures():
    check([20, 18, 15, 19, 23, 21], [23, 19, 19, 23, None, None])


def test_rising_numbers():
    check([1, 2, 3], [2, 3, None])


def test_falling_numbers():
    check([3, 2, 1], [None, None, None])


def test_equal_numbers_are_not_greater():
    check([2, 2, 3], [3, 3, None])


def test_no_numbers():
    check([], [])


class Counted(int):
    """A number that counts how often it is compared with another one."""

    comparisons = 0

    def __lt__(self, other: int) -> bool:
        Counted.comparisons += 1
        return int(self) < int(other)

    def __le__(self, other: int) -> bool:
        Counted.comparisons += 1
        return int(self) <= int(other)

    def __gt__(self, other: int) -> bool:
        Counted.comparisons += 1
        return int(self) > int(other)

    def __ge__(self, other: int) -> bool:
        Counted.comparisons += 1
        return int(self) >= int(other)


def test_many_numbers_in_a_single_pass():
    numbers: list[int] = [Counted(number) for number in range(1000, 0, -1)]
    Counted.comparisons = 0
    result = next_greater(numbers)
    check_equal("the number of answers", len(result or []), 1000)
    if Counted.comparisons > 5000:
        raise CheckFailed(f"{Counted.comparisons} comparisons are too many for 1000 numbers")
