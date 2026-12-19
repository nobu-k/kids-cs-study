def check(rule: int, expected: list[int]) -> None:
    cells = [next_cell(rule, case >> 2 & 1, case >> 1 & 1, case & 1) for case in range(7, -1, -1)]
    check_equal(f"the cells below 111, 110, 101, 100, 011, 010, 001, 000 for rule {rule}", cells, expected)


def test_rule_30():
    check(30, [0, 0, 0, 1, 1, 1, 1, 0])


def test_rule_90():
    check(90, [0, 1, 0, 1, 1, 0, 1, 0])


def test_the_simplest_rules():
    check(0, [0] * 8)
    check(255, [1] * 8)
