def run_while(statement: While, state: State) -> None:
    """Executes the body of a While as long as the condition is true."""
    #: begin
    while evaluate(statement.condition, state) != 0:
        run_block(statement.body, state)
    #: end
