def compile_block(block: Block) -> Code:
    """Returns the code for all statements of a block."""
    return [instruction for statement in block for instruction in compile_statement(statement)]


def compile_statement(statement: Statement) -> Code:
    """Returns the code for a statement. It leaves nothing on the stack."""
    if isinstance(statement, If):
        return compile_if(statement)
    if isinstance(statement, While):
        return compile_while(statement)
    #: begin
    code = compile_expression(statement.value)
    if isinstance(statement, Set):
        return code + [("store", statement.name)]
    return code + [("print",)]
    #: end
