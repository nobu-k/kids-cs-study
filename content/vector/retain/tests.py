def is_even(number: int) -> bool:
    return number % 2 == 0


def test_retain_some_elements():
    v = vector_of([7, 2, 5, 8])
    v.retain(is_even)
    check_equal("the elements", elements(v), [2, 8])


def test_retain_keeps_the_order():
    v = vector_of([4, 1, 2, 3, 8, 5, 6])
    v.retain(is_even)
    check_equal("the elements", elements(v), [4, 2, 8, 6])


def test_retain_everything():
    v = vector_of([2, 4, 6])
    v.retain(is_even)
    check_equal("the elements", elements(v), [2, 4, 6])


def test_retain_nothing():
    v = vector_of([1, 3, 5])
    v.retain(is_even)
    check_equal("the elements", elements(v), [])


def test_retain_empties_the_slots():
    v = vector_of([7, 2, 5, 8])
    v.retain(is_even)
    check_equal("len(v)", len(v), 2)
    check_free_slots(v)


def test_retain_asks_once_for_each_element():
    asked = []

    def keep(number: int) -> bool:
        asked.append(number)
        return is_even(number)

    vector_of([7, 2, 5, 8]).retain(keep)
    check_equal("the elements keep was called with", sorted(asked), [2, 5, 7, 8])
