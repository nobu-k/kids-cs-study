def test_pictures():
    for rule in (30, 90, 110):
        size = 79
        rows = [[int(i == (size - 2 if rule == 110 else size // 2)) for i in range(size)]]
        for _ in range(38):
            rows.append(next_row(rule, rows[-1]) or [0] * size)
        show_picture(f"Rule {rule}", picture_of(rows))
    check_equal("the cells in the last row of rule 90", next_row(90, [0, 1, 0]), [1, 0, 1])


def test_rule_30():
    check_equal("next_row(30, [0, 0, 1, 0, 0])", next_row(30, [0, 0, 1, 0, 0]), [0, 1, 1, 1, 0])
    check_equal("next_row(30, [0, 1, 1, 1, 0])", next_row(30, [0, 1, 1, 1, 0]), [1, 1, 0, 0, 1])


def test_the_row_is_a_ring():
    check_equal("next_row(90, [1, 0, 0, 0, 0])", next_row(90, [1, 0, 0, 0, 0]), [0, 1, 0, 0, 1])
