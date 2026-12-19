def refutes(name: str, halts: Callable[[Contrary], bool]) -> None:
    program = Contrary(halts)
    claim = "stops" if halts(program) else "runs forever"
    truth = program.run()
    check_equal(f"{name} claims that the program {claim}. Is that wrong?", truth in ("stops", "runs forever") and truth != claim, True)


def test_an_optimist():
    refutes("an optimist", lambda program: True)


def test_a_pessimist():
    refutes("a pessimist", lambda program: False)


def test_somebody_who_looks_at_the_program():
    refutes("somebody who looks at the name", lambda program: len(type(program).__name__) % 2 == 0)


def test_the_exact_answers():
    check_equal("Contrary(optimist).run()", Contrary(lambda program: True).run(), "runs forever")
    check_equal("Contrary(pessimist).run()", Contrary(lambda program: False).run(), "stops")
