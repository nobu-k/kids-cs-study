def check(text: str, expected: str) -> None:
    check_equal(f"fold({text})", fold(parse_one(text)), parse_one(expected))


def test_two_numbers():
    check("60 * 60", "3600")


def test_several_levels():
    check("(1 + 2) * (3 + 4)", "21")


def test_a_part_of_the_tree():
    check("x * (60 * 60)", "x * 3600")
    check("(1 + 1) * x + 5 * 2", "2 * x + 10")


def test_nothing_to_do():
    check("x + y", "x + y")
    check("7", "7")


def test_fewer_steps():
    value = parse_one("x * (60 * 60) + (10 - 3)")
    steps = []
    for expression in (value, fold(value)):
        loop = While(parse_one("x > 0"), [Set("y", expression), Set("x", parse_one("x - 1"))])
        steps.append(execute_code(compile_block([loop]), {"x": 100})[1])
    check_equal("steps of a loop before and after fold", steps, [1904, 1504])
