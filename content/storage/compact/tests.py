def check(
    slots: list[tuple[int, int] | None], page_size: int, expected: list[tuple[int, int] | None]
) -> None:
    check_equal(f"compact({slots}, {page_size})", compact(slots, page_size), expected)


def test_a_hole_in_the_middle():
    check([(90, 10), None, (50, 20)], 100, [(90, 10), None, (70, 20)])


def test_no_holes():
    check([(90, 10), (70, 20)], 100, [(90, 10), (70, 20)])


def test_everything_is_deleted():
    check([None, None], 100, [None, None])


def test_rows_in_another_order():
    check([(40, 10), (90, 10), None, (60, 5)], 100, [(90, 10), (80, 10), None, (75, 5)])
