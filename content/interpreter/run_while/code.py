def run_while(statement, state):
    """Executes the body of a While as long as the condition is true."""
    #: begin
    while evaluate(statement.condition, state) != 0:
        run_block(statement.body, state)
    #: end
