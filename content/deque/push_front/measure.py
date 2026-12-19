def with_deque(count: int) -> float:
    def action() -> None:
        deque = Deque()
        for i in range(count):
            deque.push_front(i)

    return time_of(action)


def with_list(count: int) -> float:
    def action() -> None:
        numbers = []
        for i in range(count):
            numbers.insert(0, i)

    return time_of(action)


def measure_all() -> None:
    cases = {"deque": with_deque, "Python list": with_list}
    measure("Adding n elements at the front", "n", [2500, 5000, 10000, 20000, 30000], cases)
