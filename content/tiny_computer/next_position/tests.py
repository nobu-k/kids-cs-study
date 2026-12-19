def check(value: int, position: int, name: str, number: int, expected: int) -> None:
    c = computer_with([0], value, position)
    what = f"next_position({name!r}, {number}) at position {position} with {value} in the register"
    check_equal(what, c.next_position(name, number), expected)


def test_other_instructions():
    check(0, 4, "add", 0, 5)
    check(0, 0, "set", 7, 1)


def test_jump():
    check(3, 4, "jump", 1, 1)
    check(0, 4, "jump", 9, 9)


def test_jump_if_zero():
    check(0, 4, "jump_if_zero", 9, 9)
    check(3, 4, "jump_if_zero", 9, 5)
    check(-1, 4, "jump_if_zero", 9, 5)
