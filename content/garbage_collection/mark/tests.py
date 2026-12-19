def check(memory: Memory, roots: list[int], expected: set[int]) -> None:
    check_equal(f"mark({memory}, {roots})", mark(memory, roots), expected)


def test_the_example():
    check({1: [2, 3], 2: [], 3: [], 4: [3]}, [1], {1, 2, 3})


def test_a_long_chain():
    check({1: [2], 2: [3], 3: [4], 4: []}, [2], {2, 3, 4})


def test_a_circle():
    check({1: [2], 2: [1], 3: [4], 4: [3]}, [1], {1, 2})


def test_several_roots():
    check({1: [], 2: [3], 3: [], 4: []}, [1, 2], {1, 2, 3})


def test_no_roots():
    check({1: [2], 2: [1]}, [], set())
