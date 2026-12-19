# Functions used by the tests.
from collections.abc import Callable


def parse_one(text: str) -> Expression:
    """Returns the tree of an expression."""
    return parse_expression(deque(re.findall(r"\w+|==|\S", text)))


def execute_code(
    code: Code, variables: dict[str, int] | None = None, limit: int = 10000
) -> tuple[list[int], int]:
    """Runs the code on the machine. Returns the output and the number of steps."""
    variables = dict(variables or {})
    stack, output = [], []
    position = steps = 0
    while position < len(code):
        steps += 1
        if steps > limit:
            raise RuntimeError(f"the code has not stopped after {limit} steps")
        name, *rest = code[position]
        position += 1
        if name == "push":
            stack.append(rest[0])
        elif name == "calculate":
            right, left = stack.pop(), stack.pop()
            stack.append(apply(rest[0], left, right))
        elif name == "load":
            stack.append(variables[rest[0]])
        elif name == "store":
            variables[rest[0]] = stack.pop()
        elif name == "print":
            output.append(stack.pop())
        elif name == "skip" or stack.pop() == 0:
            position += rest[0]
    return output, steps


def check_output(
    compile: Callable[[Block], Code], text: str, expected: list[int], **variables: int
) -> None:
    """Compiles and runs a program, and checks what it prints."""
    code = compile(parse(text))
    output, _ = execute_code(code, variables)
    check_equal(f"the output of {text!r} with {variables}, compiled to {code}", output, expected)
