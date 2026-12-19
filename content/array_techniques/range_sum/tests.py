NUMBERS = [3, 1, 4, 1, 5]


def check(low: int, high: int, expected: int) -> None:
    prefix = prefix_sums(NUMBERS)
    check_equal(f"the sum of {NUMBERS} from {low} up to {high}", range_sum(prefix, low, high), expected)


def test_in_the_middle():
    check(1, 4, 6)


def test_from_the_beginning():
    check(0, 3, 8)


def test_up_to_the_end():
    check(3, 5, 6)


def test_all_numbers():
    check(0, 5, 14)


def test_one_number():
    check(2, 3, 4)


def test_no_numbers():
    check(2, 2, 0)


def test_negative_numbers():
    prefix = prefix_sums([5, -7, 2])
    check_equal("the sum of [5, -7, 2] from 1 up to 3", range_sum(prefix, 1, 3), -5)


def test_many_questions():
    prefix = prefix_sums(list(range(20000)))
    check_fast(
        "5000 sums of 10000 numbers each",
        lambda: [range_sum(prefix, low, low + 10000) for low in range(5000)],
    )
