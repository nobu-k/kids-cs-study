SQUARE = "function square(x) { result = x * x }  "


def check(text: str, expected: list[int]) -> None:
    check_equal(f"run({text!r})", run(text), expected)


def test_a_call():
    check(SQUARE + "print square(3)", [9])


def test_two_parameters():
    check("function area(a, b) { result = a * b }  print area(3, 4)", [12])


def test_the_variables_outside_do_not_change():
    check(SQUARE + "x = 5  print square(3) + x", [14])


def test_a_call_in_a_call():
    check(SQUARE + "print square(square(3))", [81])


def test_recursion():
    text = "function f(n) { if n == 0 { result = 1 } else { result = n * f(n - 1) } }  print f(5)"
    check(text, [120])
