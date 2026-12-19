def check(tokens: list[str], expected: dict[str, list[str]]) -> None:
    check_equal(f"split_clauses({tokens})", split_clauses(tokens), expected)


def test_two_clauses():
    check(["SELECT", "title", "FROM", "book"], {"SELECT": ["title"], "FROM": ["book"]})


def test_several_columns():
    check(
        ["SELECT", "title", ",", "year", "FROM", "book", "ORDER", "BY", "year", "DESC"],
        {"SELECT": ["title", "year"], "FROM": ["book"], "ORDER": ["year", "DESC"]},
    )


def test_a_condition():
    check(
        ["SELECT", "title", "FROM", "book", "WHERE", "year", "=", "1815", "LIMIT", "3"],
        {"SELECT": ["title"], "FROM": ["book"], "WHERE": ["year", "=", "1815"], "LIMIT": ["3"]},
    )
