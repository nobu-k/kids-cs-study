def test_dedup_drops_repeated_neighbours():
    v = vector_of([7, 7, 2, 2, 2, 9])
    v.dedup()
    check_equal("the elements", elements(v), [7, 2, 9])


def test_dedup_keeps_equal_elements_that_are_apart():
    v = vector_of([7, 7, 2, 2, 2, 7])
    v.dedup()
    check_equal("the elements", elements(v), [7, 2, 7])


def test_dedup_without_repetitions():
    v = vector_of([7, 2, 9])
    v.dedup()
    check_equal("the elements", elements(v), [7, 2, 9])


def test_dedup_when_all_elements_are_equal():
    v = vector_of([5, 5, 5, 5])
    v.dedup()
    check_equal("the elements", elements(v), [5])


def test_dedup_an_empty_vector():
    v = Vector()
    v.dedup()
    check_equal("the elements", elements(v), [])


def test_dedup_empties_the_slots():
    v = vector_of([7, 7, 2, 2])
    v.dedup()
    check_equal("len(v)", len(v), 2)
    check_free_slots(v)
