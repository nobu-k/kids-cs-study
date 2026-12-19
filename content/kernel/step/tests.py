def check(
    instruction: Instruction,
    value: int,
    expected_call: Call | None,
    expected_position: int,
    expected_value: int,
) -> None:
    process = Process([("add", 0), instruction, ("add", 0)], position=1, value=value)
    call = step(process)
    check_equal(f"step with {instruction}, the result", call, expected_call)
    check_equal(f"{instruction}: the position", process.position, expected_position)
    check_equal(f"{instruction}: the value", process.value, expected_value)


def test_add():
    check(("add", 5), 2, None, 2, 7)


def test_jump():
    check(("jump", 0), 3, None, 0, 3)


def test_jump_with_zero():
    check(("jump", 0), 0, None, 2, 0)


def test_system_call():
    check(("call", "sleep", 3), 4, ("sleep", 3), 2, 4)
