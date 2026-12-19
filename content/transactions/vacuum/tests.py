def check(versions: list[tuple[int, int]], oldest: int, expected: list[tuple[int, int]]) -> None:
    check_equal(f"vacuum({versions}, {oldest})", vacuum(versions, oldest), expected)


def test_two_can_go():
    check([(10, 100), (20, 80), (30, 50), (40, 70)], 35, [(30, 50), (40, 70)])


def test_exactly_at_the_time():
    check([(10, 100), (20, 80), (30, 50)], 20, [(20, 80), (30, 50)])


def test_everybody_sees_the_newest():
    check([(10, 100), (20, 80)], 99, [(20, 80)])


def test_all_are_still_necessary():
    check([(10, 100), (20, 80)], 5, [(10, 100), (20, 80)])


def test_no_versions():
    check([], 5, [])
