def check(items: list[int], expected: list[list[int]]) -> None:
    check_equal(f"permutations({items}), sorted", sorted(permutations(items)), expected)


def test_one_item():
    check([5], [[5]])


def test_two_items():
    check([1, 2], [[1, 2], [2, 1]])


def test_three_items():
    check([1, 2, 3], [[1, 2, 3], [1, 3, 2], [2, 1, 3], [2, 3, 1], [3, 1, 2], [3, 2, 1]])


def test_no_items():
    check([], [[]])


def test_six_items():
    result = permutations([1, 2, 3, 4, 5, 6])
    check_equal("the number of orders of 6 items", len(result), 720)
    check_equal("how many of them are different", len(set(map(tuple, result))), 720)


def test_the_list_stays_the_same():
    items = [1, 2, 3]
    permutations(items)
    check_equal("the items after the call", items, [1, 2, 3])
