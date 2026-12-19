def check(first: list[int], second: list[int], expected: list[int]) -> None:
    check_equal(f"merge_counts({first}, {second})", merge_counts(first, second), expected)


def test_the_example():
    check([9, 2, 0], [7, 5, 1], [9, 5, 1])


def test_the_order_does_not_matter():
    check([7, 5, 1], [9, 2, 0], [9, 5, 1])


def test_twice_does_no_harm():
    check([9, 5, 1], [7, 5, 1], [9, 5, 1])
    check([9, 5, 1], [9, 5, 1], [9, 5, 1])


def test_three_computers():
    tokyo, paris, lima = [9, 2, 0], [7, 5, 1], [0, 0, 4]
    one = merge_counts(merge_counts(tokyo, paris), lima)
    other = merge_counts(lima, merge_counts(paris, tokyo))
    check_equal("the likes if Tokyo begins", one, [9, 5, 4])
    check_equal("the likes if Lima begins", other, [9, 5, 4])
