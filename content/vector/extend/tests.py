def test_extend_adds_at_the_end():
    v = vector_of([7, 5])
    v.extend([2, 9])
    check_equal("the elements", elements(v), [7, 5, 2, 9])


def test_extend_an_empty_vector():
    v = Vector()
    v.extend([2, 9])
    check_equal("the elements", elements(v), [2, 9])


def test_extend_by_nothing():
    v = vector_of([7, 5])
    v.extend([])
    check_equal("the elements", elements(v), [7, 5])


def test_extend_by_more_than_there_is_room_for():
    v = vector_of([0, 1, 2])
    v.extend(list(range(3, 20)))
    check_equal("the elements", elements(v), list(range(20)))
