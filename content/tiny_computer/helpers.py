# Functions used by the tests.
def computer_with(memory, value=0, position=0):
    """Creates a computer in the middle of its work."""
    result = Computer(memory)
    result.value = value
    result.position = position
    return result
