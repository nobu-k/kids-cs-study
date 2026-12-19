def check(parents: dict[int, int], process: int, expected: dict[int, int]) -> None:
    check_equal(f"end_process({parents}, {process})", end_process(parents, process), expected)


def test_one_orphan():
    check({20: 1, 31: 20}, 20, {31: 1})


def test_grandchildren_keep_their_parent():
    check({20: 1, 31: 20, 45: 31, 46: 20}, 20, {31: 1, 45: 31, 46: 1})


def test_no_children():
    check({20: 1, 31: 20}, 31, {20: 1})
