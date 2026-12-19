def check(items: list[int], expected: list[list[int]]) -> None:
    check_equal(f"subsets({items}), sorted", sorted(subsets(items)), expected)


def test_one_item():
    check([5], [[], [5]])


def test_two_items():
    check([1, 2], [[], [1], [1, 2], [2]])


def test_three_items():
    check([1, 2, 3], [[], [1], [1, 2], [1, 2, 3], [1, 3], [2], [2, 3], [3]])


def test_no_items():
    check([], [[]])


def test_the_order_inside():
    check([3, 1], [[], [1], [3], [3, 1]])


def test_ten_items():
    result = subsets(list(range(10)))
    check_equal("the number of subsets of 10 items", len(result), 1024)
    check_equal("how many of them are different", len(set(map(tuple, result))), 1024)


def test_the_list_stays_the_same():
    items = [1, 2, 3]
    subsets(items)
    check_equal("the items after the call", items, [1, 2, 3])
