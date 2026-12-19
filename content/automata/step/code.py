# What to do in a state when a symbol is read: the symbol to write, the step to the
# left (-1) or to the right (1), and the next state.
type Rules = dict[tuple[str, str], tuple[str, int, str]]


class Machine:
    """A Turing machine. The text is on its tape, beginning at position 0."""

    def __init__(self, state: str, text: str) -> None:
        self.state = state
        self.position = 0
        # The symbol at each position. An empty cell contains "_".
        self.tape = dict(enumerate(text))


def step(machine: Machine, rules: Rules) -> bool:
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
