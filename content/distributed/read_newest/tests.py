def check(
    answers: list[tuple[int, str]], written: int, computers: int, expected: str | None
) -> None:
    result = read_newest(answers, written, computers)
    check_equal(f"read_newest({answers}, {written}, {computers})", result, expected)


def test_three_and_three():
    check([(1, "old"), (2, "new"), (1, "old")], 3, 5, "new")


def test_too_few_answers():
    check([(1, "old"), (1, "old")], 3, 5, None)


def test_written_everywhere():
    check([(7, "new")], 5, 5, "new")


def test_several_old_versions():
    check([(2, "b"), (9, "i"), (1, "a"), (5, "e")], 2, 5, "i")
