class Machine:
    """A Turing machine. The text is on its tape, beginning at position 0."""

    def __init__(self, state, text):
        self.state = state
        self.position = 0
        # The symbol at each position. An empty cell contains "_".
        self.tape = dict(enumerate(text))


def step(machine, rules):
    """Executes one step. Returns False if there is no rule for it."""
    #: begin
    symbol = machine.tape.get(machine.position, "_")
    if (machine.state, symbol) not in rules:
        return False
    written, move, state = rules[(machine.state, symbol)]
    machine.tape[machine.position] = written
    machine.position += move
    machine.state = state
    return True
    #: end
