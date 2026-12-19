def execute(statement: Statement, state: State) -> None:
    """Executes a single statement."""
    #: begin
    if isinstance(statement, Set):
        state.variables[statement.name] = evaluate(statement.value, state)
    if isinstance(statement, Print):
        state.output.append(evaluate(statement.value, state))
    #: end
    if isinstance(statement, If):
        run_if(statement, state)
    if isinstance(statement, While):
        run_while(statement, state)
    if isinstance(statement, Function):
        state.functions[statement.name] = statement
