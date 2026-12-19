def run_if(statement: If, state: State) -> None:
    """Executes one of the two blocks of an If."""
    #: begin
    if evaluate(statement.condition, state) != 0:
        run_block(statement.then, state)
    else:
        run_block(statement.otherwise, state)
    #: end
