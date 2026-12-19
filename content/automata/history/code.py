def history(rules: Rules, size: int) -> list[list[str]]:
    """Returns the cells from -size to size after each step, beginning with an empty tape."""
    #: begin
    machine = Machine("A", "")
    rows = []
    while step(machine, rules):
        rows.append([machine.tape.get(i, "_") for i in range(-size, size + 1)])
    return rows
    #: end
