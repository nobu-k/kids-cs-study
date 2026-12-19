def check(parents: dict[int, int], process: int, expected: list[int]) -> None:
    check_equal(f"descendants({parents}, {process})", descendants(parents, process), expected)


def test_the_terminal():
    check({20: 1, 22: 1, 31: 20, 45: 31, 60: 22}, 20, [20, 31, 45])


def test_no_children():
    check({20: 1, 22: 1, 31: 20}, 31, [31])


def test_everybody():
    check({2: 1, 3: 2, 4: 2, 5: 3}, 1, [1, 2, 3, 4, 5])
