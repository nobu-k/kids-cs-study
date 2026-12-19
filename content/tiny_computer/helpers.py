# Functions used by the tests.
def computer_with(memory: list[int], value: int = 0, position: int = 0) -> Computer:
    """Creates a computer in the middle of its work."""
    result = Computer(memory)
    result.value = value
    result.position = position
    return result
