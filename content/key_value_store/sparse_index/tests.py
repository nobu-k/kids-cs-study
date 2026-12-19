def check(keys: list[str], step: int, expected: list[tuple[str, int]]) -> None:
    check_equal(f"sparse_index({keys}, {step})", sparse_index(keys, step), expected)


def test_seven_animals():
    check(
        ["ant", "bee", "cat", "cow", "dog", "eel", "fox"],
        3,
        [("ant", 0), ("cow", 3), ("fox", 6)],
    )


def test_every_key():
    check(["a", "b"], 1, [("a", 0), ("b", 1)])


def test_a_step_that_is_too_large():
    check(["a", "b", "c"], 10, [("a", 0)])


def test_an_empty_table():
    check([], 2, [])
