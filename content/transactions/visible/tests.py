def check(versions: list[tuple[int, int]], snapshot: int, expected: int | None) -> None:
    check_equal(f"visible({versions}, {snapshot})", visible(versions, snapshot), expected)


def test_between_two_versions():
    check([(10, 100), (20, 80), (30, 50)], 25, 80)


def test_exactly_at_the_time():
    check([(10, 100), (20, 80), (30, 50)], 20, 80)


def test_the_newest_one():
    check([(10, 100), (20, 80), (30, 50)], 99, 50)


def test_it_did_not_exist_yet():
    check([(10, 100)], 5, None)


def test_no_versions():
    check([], 5, None)
