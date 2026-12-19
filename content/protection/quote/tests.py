def check(text: str, expected: str) -> None:
    check_equal(f"quote({text!r})", quote(text), expected)


def test_a_harmless_name():
    check("Ana", "'Ana'")


def test_an_attack():
    check("x' OR '1' = '1", "'x'' OR ''1'' = ''1'")


def test_an_honest_name():
    check("O'Brien", "'O''Brien'")


def test_only_a_mark():
    check("'", "''''")
    check("", "''")
