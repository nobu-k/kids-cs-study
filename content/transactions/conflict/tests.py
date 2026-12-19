def check(first: Step, second: Step, expected: bool) -> None:
    check_equal(f"conflict({first}, {second})", conflict(first, second), expected)


def test_two_reads():
    check((1, "read", "seat 12"), (2, "read", "seat 12"), False)


def test_read_and_write():
    check((1, "read", "seat 12"), (2, "write", "seat 12"), True)
    check((1, "write", "seat 12"), (2, "read", "seat 12"), True)


def test_two_writes():
    check((1, "write", "seat 12"), (2, "write", "seat 12"), True)


def test_different_items():
    check((1, "write", "seat 12"), (2, "write", "seat 13"), False)


def test_the_same_transaction():
    check((1, "read", "seat 12"), (1, "write", "seat 12"), False)
