def climb_with_recursion(steps: int) -> int:
    if steps < 2:
        return 1
    return climb_with_recursion(steps - 1) + climb_with_recursion(steps - 2)


def measure_all() -> None:
    cases = {
        "table": lambda steps: time_of(lambda: climb_stairs(steps)),
        "recursion": lambda steps: time_of(lambda: climb_with_recursion(steps)),
    }
    measure("Climbing n steps", "n", [2, 5, 10, 14, 17, 20, 22, 24, 25], cases)
