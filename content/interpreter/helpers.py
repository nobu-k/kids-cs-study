# Functions used by the tests.
def state_with(**variables):
    """Creates the state of a running program with these variables."""
    result = State()
    result.variables = variables
    return result


def parse_one(text):
    """Returns the tree of an expression."""
    return parse_expression(deque(re.findall(r"\w+|==|\S", text)))
