def call(expression: Call, state: State) -> int:
    """Runs a function, and returns its result."""
    function = state.functions[expression.name]
    values = [evaluate(argument, state) for argument in expression.arguments]
    #: begin
    outer = state.variables
    state.variables = dict(zip(function.parameters, values))
    run_block(function.body, state)
    result = state.variables["result"]
    state.variables = outer
    return result
    #: end
