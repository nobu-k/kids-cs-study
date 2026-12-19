def test_find_every_element():
    v = vector_of([1, 2, 4, 5, 7, 9, 12])
    for i in range(len(v)):
        check_equal(f"v.binary_search({v[i]})", v.binary_search(v[i]), i)


def test_find_every_element_of_an_even_number():
    v = vector_of([1, 2, 4, 5])
    for i in range(len(v)):
        check_equal(f"v.binary_search({v[i]})", v.binary_search(v[i]), i)


def test_find_one_of_equal_elements():
    v = vector_of([1, 3, 3, 3, 8])
    check_equal("v.binary_search(3) in [1, 2, 3]", v.binary_search(3) in [1, 2, 3], True)


def test_missing_values():
    v = vector_of([1, 2, 4, 5, 7, 9, 12])
    for value in [0, 3, 6, 13]:
        check_equal(f"v.binary_search({value})", v.binary_search(value), None)


def test_search_in_an_empty_vector():
    v = Vector()
    check_equal("v.binary_search(1)", v.binary_search(1), None)


class Counted(int):
    """A number that counts how often it is compared with another one."""

    comparisons = 0

    def __eq__(self, other: object) -> bool:
        Counted.comparisons += 1
        return int(self) == other

    def __lt__(self, other: int) -> bool:
        Counted.comparisons += 1
        return int(self) < int(other)

    def __le__(self, other: int) -> bool:
        Counted.comparisons += 1
        return int(self) <= int(other)

    def __gt__(self, other: int) -> bool:
        Counted.comparisons += 1
        return int(self) > int(other)

    def __ge__(self, other: int) -> bool:
        Counted.comparisons += 1
        return int(self) >= int(other)


def test_search_needs_few_comparisons():
    v = vector_of([Counted(i) for i in range(1000)])
    Counted.comparisons = 0
    check_equal("v.binary_search(700)", v.binary_search(Counted(700)), 700)
    # Ten steps are enough for 1000 elements, with up to three comparisons each.
    if Counted.comparisons > 30:
        raise CheckFailed(f"{Counted.comparisons} comparisons are too many for 1000 elements")
