def fold(expression: Expression) -> Expression:
    """Returns the expression, with all operations between numbers calculated."""
    #: begin
    if not isinstance(expression, Operation):
        return expression
    left = fold(expression.left)
    right = fold(expression.right)
    if isinstance(left, Number) and isinstance(right, Number):
        return Number(apply(expression.operator, left.value, right.value))
    return Operation(left, expression.operator, right)
    #: end
