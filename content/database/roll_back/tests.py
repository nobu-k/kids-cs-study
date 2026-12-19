def check(
    data: dict[str, int], changes: list[tuple[str, int | None]], expected: dict[str, int]
) -> None:
    what = f"the data after roll_back({data}, {changes})"
    roll_back(data, changes)
    check_equal(what, data, expected)


def test_one_change():
    check({"Ana": 50, "Ben": 20}, [("Ana", 100)], {"Ana": 100, "Ben": 20})


def test_changed_twice():
    check({"Ana": 10}, [("Ana", 100), ("Ana", 50)], {"Ana": 100})


def test_a_new_key():
    check({"Ana": 100, "Cem": 5}, [("Cem", None)], {"Ana": 100})
    check({"Cem": 7}, [("Cem", None), ("Cem", 5)], {})


def test_nothing_to_undo():
    check({"Ana": 100}, [], {"Ana": 100})
