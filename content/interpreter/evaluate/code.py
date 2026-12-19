def evaluate(expression: Expression, state: State) -> int:
    """Returns the value of an expression."""
    if isinstance(expression, Call):  # This is for later.
        return call(expression, state)
    #: begin
    if isinstance(expression, Number):
        return expression.value
    if isinstance(expression, Name):
        return state.variables[expression.name]
    left = evaluate(expression.left, state)
    right = evaluate(expression.right, state)
    return apply(expression.operator, left, right)
    #: end
