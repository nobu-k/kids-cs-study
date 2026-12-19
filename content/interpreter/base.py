#: include ../shared/language.py
#: baseline State: the variables, the functions, and the output of a running program
class State:
    """What a program knows while it is running."""

    def __init__(self):
        # The value of each variable.
        self.variables = {}
        # The Function for each name.
        self.functions = {}
        # What has been printed.
        self.output = []


#: provided run(text) and run_block(block, state)
def run(text):
    """Runs a program, and returns what it has printed."""
    state = State()
    run_block(parse(text), state)
    return state.output


def run_block(block, state):
    """Executes one statement after the other."""
    for statement in block:
        execute(statement, state)


#: sections
