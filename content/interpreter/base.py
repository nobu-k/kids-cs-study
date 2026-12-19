#: include ../shared/language.py
#: baseline State: the variables, the functions, and the output of a running program
class State:
    """What a program knows while it is running."""

    def __init__(self) -> None:
        # The value of each variable.
        self.variables: dict[str, int] = {}
        # The Function for each name.
        self.functions: dict[str, Function] = {}
        # What has been printed.
        self.output: list[int] = []


#: provided run(text) and run_block(block, state)
def run(text: str) -> list[int]:
    """Runs a program, and returns what it has printed."""
    state = State()
    run_block(parse(text), state)
    return state.output


def run_block(block: Block, state: State) -> None:
    """Executes one statement after the other."""
    for statement in block:
        execute(statement, state)


#: sections
