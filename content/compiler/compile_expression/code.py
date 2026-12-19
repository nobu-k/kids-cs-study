def compile_expression(expression: Expression) -> Code:
    """Returns the code that leaves the value of the expression on the stack."""
    #: begin
    if isinstance(expression, Number):
        return [("push", expression.value)]
    if isinstance(expression, Name):
        return [("load", expression.name)]
    left = compile_expression(expression.left)
    right = compile_expression(expression.right)
    return left + right + [("calculate", expression.operator)]
    #: end
