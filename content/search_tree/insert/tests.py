def test_insert_into_an_empty_tree():
    t = SearchTree()
    t.insert(5)
    check_tree(t, "5")


def test_insert_on_both_sides():
    t = SearchTree()
    t.insert(5)
    t.insert(2)
    t.insert(8)
    check_tree(t, "5(2, 8)")


def test_insert_deeper():
    t = tree(Node(5, Node(2), Node(8)))
    t.insert(7)
    check_tree(t, "5(2, 8(7, -))")
    t.insert(6)
    check_tree(t, "5(2, 8(7(6, -), -))")
    t.insert(3)
    check_tree(t, "5(2(-, 3), 8(7(6, -), -))")


def test_insert_an_element_twice():
    t = sample()
    t.insert(5)
    t.insert(7)
    check_tree(t, "5(2(1, 3), 8(7, 9))")


def test_the_order_of_insertion_determines_the_shape():
    t = SearchTree()
    for value in [1, 2, 3, 4]:
        t.insert(value)
    check_tree(t, "1(-, 2(-, 3(-, 4)))")
