def check(
    events: list[tuple[str, str]], places: int, expected: tuple[list[str], list[str]]
) -> None:
    check_equal(f"who_waits({events}, {places})", who_waits(events, places), expected)


def test_two_places():
    check(
        [("enter", "Ana"), ("enter", "Ben"), ("enter", "Cem"), ("leave", "Ana")],
        2,
        (["Ben", "Cem"], []),
    )


def test_a_lock():
    check([("enter", "Ana"), ("enter", "Ben"), ("enter", "Cem")], 1, (["Ana"], ["Ben", "Cem"]))


def test_enough_room():
    check([("enter", "Ana"), ("enter", "Ben"), ("leave", "Ana")], 5, (["Ben"], []))


def test_everybody_goes():
    check([("enter", "Ana"), ("enter", "Ben"), ("leave", "Ana"), ("leave", "Ben")], 1, ([], []))
