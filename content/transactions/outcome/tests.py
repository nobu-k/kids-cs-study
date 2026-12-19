def check(answers: list[str | None], expected: str) -> None:
    check_equal(f"outcome({answers})", outcome(answers), expected)


def test_everybody_agrees():
    check(["yes", "yes", "yes"], "commit")


def test_one_says_no():
    check(["yes", "no", "yes"], "abort")


def test_one_does_not_answer():
    check(["yes", "yes", None], "abort")


def test_nobody_answers():
    check([None, None], "abort")
