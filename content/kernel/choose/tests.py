def check(states: list[str], last: int, expected: int | None) -> None:
    processes = [Process([], state=state) for state in states]
    check_equal(f"choose with {states}, last = {last}", choose(processes, last), expected)


def test_skip_a_sleeping_one():
    check(["ready", "ready", "sleeping", "ready"], 1, 3)


def test_around_the_end():
    check(["ended", "ready", "ready", "sleeping"], 2, 1)


def test_only_the_last_one_is_ready():
    check(["ended", "ready", "sleeping"], 1, 1)


def test_nobody_is_ready():
    check(["ended", "sleeping"], 0, None)
