def check(locks: list[tuple[int, str]], transaction: int, kind: str, expected: bool) -> None:
    what = f"may_lock({locks}, {transaction}, {kind!r})"
    check_equal(what, may_lock(locks, transaction, kind), expected)


def test_nobody_has_a_lock():
    check([], 1, "read", True)
    check([], 1, "write", True)


def test_others_are_reading():
    check([(2, "read"), (3, "read")], 1, "read", True)
    check([(2, "read"), (3, "read")], 1, "write", False)


def test_somebody_is_writing():
    check([(2, "write")], 1, "read", False)
    check([(2, "write")], 1, "write", False)


def test_the_own_lock_does_not_matter():
    check([(1, "read")], 1, "write", True)
    check([(1, "write")], 1, "read", True)
