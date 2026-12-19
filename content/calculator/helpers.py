# Functions used by the tests.
from collections.abc import Callable


def describe(expression: Expression) -> str:
    """Returns an expression as text, with brackets around every operation."""
    if isinstance(expression, Number):
        return f"{expression.value:g}"
    if isinstance(expression, Name):
        return expression.name
    if isinstance(expression, Operation):
        left, right = describe(expression.left), describe(expression.right)
        return f"({left} {expression.operator} {right})"
    return repr(expression)


def check_parse(
    parse: Callable[[list[str]], Expression], text: str, expected: str, rest: str = ""
) -> None:
    """Compares the tree for the words of `text`, and the words that are left."""
    words = text.split()
    what = f"{parse.__name__}({words})"
    check_equal(what, describe(parse(words)), expected)
    check_equal(f"the words that are left after {what}", " ".join(words), rest)
