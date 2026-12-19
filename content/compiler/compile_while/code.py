def compile_while(statement: While) -> Code:
    """Returns the code for a While."""
    condition = compile_expression(statement.condition)
    body = compile_block(statement.body)
    #: begin
    code = condition + [("skip_if_zero", len(body) + 1)] + body
    return code + [("skip", -len(code) - 1)]
    #: end
