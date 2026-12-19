def calculate(code: Code) -> int:
    """Executes "push" and "calculate", and returns the last value on the stack."""
    stack = []
    for name, argument in code:
        #: begin
        if name == "push":
            stack.append(argument)
        else:
            right = stack.pop()
            left = stack.pop()
            stack.append(apply(argument, left, right))
        #: end
    return stack.pop()
