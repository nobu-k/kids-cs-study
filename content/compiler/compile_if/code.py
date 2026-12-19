def compile_if(statement: If) -> Code:
    """Returns the code for an If."""
    condition = compile_expression(statement.condition)
    then = compile_block(statement.then)
    otherwise = compile_block(statement.otherwise)
    #: begin
    then = then + [("skip", len(otherwise))]
    return condition + [("skip_if_zero", len(then))] + then + otherwise
    #: end
