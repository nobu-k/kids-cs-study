def check(
    file: tuple[int, str, str], user: str, groups: list[str], wish: int, expected: bool
) -> None:
    what = f"may_access({file}, {user!r}, {groups}, {wish})"
    check_equal(what, may_access(file, user, groups, wish), expected)


def test_the_owner():
    check((416, "ana", "team"), "ana", [], 4, True)
    check((416, "ana", "team"), "ana", [], 2, True)


def test_somebody_in_the_group():
    check((416, "ana", "team"), "ben", ["chess", "team"], 4, True)
    check((416, "ana", "team"), "ben", ["chess", "team"], 2, False)


def test_somebody_else():
    check((416, "ana", "team"), "cem", ["chess"], 4, False)


def test_the_first_group_that_fits_decides():
    check((63, "ana", "team"), "ana", ["team"], 4, False)
    check((63, "ana", "team"), "cem", [], 4, True)
