ENDLESS = [("add", 1), ("jump", 0)]
TALKATIVE = [("add", 1), ("add", 1), ("call", "print", 0), ("jump", 0)]


def check(
    program: list[Instruction], slice: int, expected_call: Call | None, expected_value: int
) -> None:
    process = Process(program)
    call = run_slice(process, slice)
    check_equal(f"run_slice with {program}, {slice} steps", call, expected_call)
    check_equal("the value afterwards", process.value, expected_value)


def test_the_time_is_over():
    check(ENDLESS, 3, None, 2)
    check(ENDLESS, 1000, None, 500)


def test_a_system_call():
    check(TALKATIVE, 100, ("print", 0), 2)


def test_just_not_reached():
    check(TALKATIVE, 2, None, 2)
    check(TALKATIVE, 3, ("print", 0), 2)
