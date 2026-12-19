PRINT = ("call", "print", 0)
EXIT = ("call", "exit", 0)


def countdown(start: int) -> list[Instruction]:
    return [("add", start), PRINT, ("add", -1), ("jump", 1), EXIT]


def check(programs: list[list[Instruction]], expected: list[int]) -> None:
    processes = [Process(program) for program in programs]
    output = run_kernel(processes)
    print("The programs have printed:", *output)
    check_equal(f"run_kernel with {len(programs)} programs", output, expected)


def test_one_program():
    check([countdown(3)], [3, 2, 1])


def test_two_programs_take_turns():
    check([countdown(3), countdown(13)], [3, 13, 2, 12, 1, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1])


def test_a_sleeping_program():
    sleeper = [("add", 99), ("call", "sleep", 5), PRINT, EXIT]
    check([sleeper, countdown(3)], [3, 2, 1, 99])


def test_an_endless_loop_does_not_stop_the_others():
    endless = [("add", 1), ("jump", 0)]
    check([endless, countdown(3)], [3, 2, 1])


def test_nobody_is_ready():
    check([[("call", "sleep", 20), ("add", 5), PRINT, EXIT]], [5])
