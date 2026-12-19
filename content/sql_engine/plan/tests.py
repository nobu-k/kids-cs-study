def check(clauses: dict[str, list[str]], expected: list[str]) -> None:
    check_equal(f"plan({clauses})", plan(clauses), expected)


def test_a_short_query():
    check({"SELECT": ["title"], "FROM": ["book"]}, ["FROM", "SELECT"])


def test_a_condition_and_a_limit():
    check(
        {"SELECT": ["title"], "FROM": ["book"], "WHERE": ["year", ">", "1900"], "LIMIT": ["3"]},
        ["FROM", "WHERE", "LIMIT", "SELECT"],
    )


def test_groups():
    check(
        {
            "SELECT": ["name", "count"],
            "FROM": ["book"],
            "JOIN": ["author", "ON", "author_id", "=", "id"],
            "GROUP": ["name"],
            "ORDER": ["count", "DESC"],
        },
        ["FROM", "JOIN", "GROUP", "ORDER", "SELECT"],
    )
