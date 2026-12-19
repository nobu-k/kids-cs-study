def check(start: str, goal: str, steps: int) -> None:
    """Checks a ladder. There may be several right ones."""
    ladder = find_ladder(WORDS, start, goal)
    what = f'find_ladder(words, "{start}", "{goal}")'
    if not ladder:
        raise CheckFailed(f"{what} has not found the ladder")
    print(" ".join(ladder))
    check_equal(f"the first word of {what}", ladder[0], start)
    check_equal(f"the last word of {what}", ladder[-1], goal)
    for a, b in zip(ladder, ladder[1:]):
        if b not in WORDS or sum(x != y for x, y in zip(a, b)) != 1:
            raise CheckFailed(f'{what}: the step from "{a}" to "{b}" is not allowed')
    check_equal(f"the number of steps of {what}", len(ladder) - 1, steps)


def test_from_cold_to_warm():
    check("cold", "warm", 4)


def test_from_time_to_gold():
    check("time", "gold", 7)


def test_from_nice_to_bark():
    check("nice", "bark", 13)


def test_only_one_step():
    ladder = find_ladder(["cat", "cot"], "cat", "cot")
    check_equal('find_ladder(words, "cat", "cot")', ladder, ["cat", "cot"])


def test_start_and_goal_are_the_same():
    check_equal('find_ladder(words, "cat", "cat")', find_ladder(["cat"], "cat", "cat"), ["cat"])


def test_there_is_no_ladder():
    check_equal('find_ladder(words, "cold", "echo")', find_ladder(WORDS, "cold", "echo"), None)
