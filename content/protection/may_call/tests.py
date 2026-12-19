def check(rules: list[tuple[bool, str]], call: str, expected: bool) -> None:
    check_equal(f"may_call({rules}, {call!r})", may_call(rules, call), expected)


def test_allowed_and_denied():
    check([(True, "read"), (False, "write"), (False, "*")], "read", True)
    check([(True, "read"), (False, "write"), (False, "*")], "write", False)


def test_everything_else():
    check([(False, "write"), (True, "*")], "time", True)
    check([(False, "write"), (True, "*")], "write", False)


def test_the_first_rule_wins():
    check([(True, "*"), (False, "write")], "write", True)


def test_no_rule_fits():
    check([(True, "read")], "connect", False)
    check([], "read", False)
