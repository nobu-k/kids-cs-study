def evaluate(expression, variables):
    """Returns the value of `expression`. `variables` contains the values of the names."""
    #: begin
    if isinstance(expression, Number):
        return expression.value
    if isinstance(expression, Name):
        if expression.name not in variables:
            raise ValueError(f"unknown name {expression.name}")
        return variables[expression.name]
    left = evaluate(expression.left, variables)
    right = evaluate(expression.right, variables)
    if expression.operator == "+":
        return left + right
    if expression.operator == "-":
        return left - right
    if expression.operator == "*":
        return left * right
    return left / right
    #: end
