def check_insert(values: list[int], expected: str) -> None:
    t = BalancedTree()
    for value in values:
        t.insert(value)
    check_node(f"the tree after inserting {values}", t._root, expected)


def test_insert_without_rotations():
    check_insert([5], "5")
    check_insert([5, 2, 8, 9], "5(2, 8(-, 9))")


def test_insert_with_one_rotation():
    check_insert([1, 2, 3], "2(1, 3)")
    check_insert([3, 2, 1], "2(1, 3)")


def test_insert_with_two_rotations():
    check_insert([1, 3, 2], "2(1, 3)")
    check_insert([3, 1, 2], "2(1, 3)")


def test_insert_in_ascending_order():
    check_insert([1, 2, 3, 4, 5, 6, 7], "4(2(1, 3), 6(5, 7))")


def test_insert_an_element_twice():
    check_insert([5, 2, 8, 2, 5], "5(2, 8)")


def test_insert_many_elements():
    t = BalancedTree()
    for value in range(1000):
        t.insert(value)
    check_balance(t._root)
    check_equal("the height", check_heights(t._root), 10)


def test_insert_many_elements_in_mixed_order():
    t = BalancedTree()
    for i in range(101):
        t.insert((i * 37) % 101)
        check_balance(t._root)
    check_equal("the elements", elements(t._root), list(range(101)))
