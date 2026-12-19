def measure_all() -> None:
    cases = {
        "loop": lambda steps: time_of(lambda: climb_stairs(steps)),
        "memo": lambda steps: time_of(lambda: climb_with_memo(steps, {})),
        "recursion": lambda steps: time_of(lambda: climb_with_recursion(steps)),
    }
    measure("Climbing n steps", "n", [2, 5, 10, 14, 17, 20, 22, 24, 25], cases)
