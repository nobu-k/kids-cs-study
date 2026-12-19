def loop(n: int) -> int:
    result = 0
    for number in range(1, n + 1):
        result += number
    return result


def measure_all() -> None:
    cases = {
        "loop": lambda n: time_of(lambda: loop(n)),
        "sum_up_to": lambda n: time_of(lambda: sum_up_to(n)),
    }
    measure("O(n) and O(1)", "n", [20000, 40000, 60000, 80000, 100000], cases)
