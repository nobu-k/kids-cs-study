def test_pop_returns_the_last_element():
    v = vector_of([7, 2, 9])
    check_equal("v.pop()", v.pop(), 9)
    check_equal("the elements", elements(v), [7, 2])


def test_pop_until_empty():
    v = vector_of([7, 2, 9])
    check_equal("the popped elements", [v.pop(), v.pop(), v.pop()], [9, 2, 7])
    check_equal("len(v)", len(v), 0)


def test_pop_from_an_empty_vector():
    v = Vector()
    check_raises("v.pop()", IndexError, lambda: v.pop())
    check_equal("len(v)", len(v), 0)


def test_push_after_pop():
    v = vector_of([7, 2, 9])
    v.pop()
    v.push(5)
    check_equal("the elements", elements(v), [7, 2, 5])


def test_pop_empties_the_slot():
    v = vector_of([7, 2, 9])
    v.pop()
    check_equal("len(v)", len(v), 2)
    check_free_slots(v)
