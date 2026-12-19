#: baseline Computer: memory, value, position and output
# The name of an instruction and a number, e.g. ("load", 3).
type Instruction = tuple[str, int]


class Computer:
    """A processor with a single register, and its memory."""

    def __init__(self, memory: list[int]) -> None:
        # A list of numbers. The address of a number is its index.
        self.memory = list(memory)
        # The register: the number that the processor is working with.
        self.value = 0
        # The index of the next instruction in the program.
        self.position = 0
        # Everything that the program has printed.
        self.output: list[int] = []

    #: sections
