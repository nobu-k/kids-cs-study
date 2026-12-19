def check(states: list[tuple[str, int]], now: int, expected: list[str]) -> None:
    processes = [Process([], state=state, wake_at=wake_at) for state, wake_at in states]
    wake_up(processes, now)
    check_equal(f"the states at {now}", [process.state for process in processes], expected)


def test_one_wakes_up():
    processes = [("ready", 0), ("sleeping", 13), ("sleeping", 20), ("ended", 0)]
    check(processes, 13, ["ready", "ready", "sleeping", "ended"])


def test_too_early():
    check([("sleeping", 13)], 12, ["sleeping"])


def test_much_too_late():
    check([("sleeping", 13), ("sleeping", 5)], 99, ["ready", "ready"])
