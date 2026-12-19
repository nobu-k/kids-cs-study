#: provided Computer(memory) with run(program): what you have built in the last chapter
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

    def step(self, program: list[Instruction]) -> bool:
        name, number = program[self.position]
        self.position += 1
        if name == "set":
            self.value = number
        elif name == "load":
            self.value = self.memory[number]
        elif name == "store":
            self.memory[number] = self.value
        elif name == "print":
            self.output.append(self.value)
        elif name == "add":
            self.value += self.memory[number]
        elif name == "subtract":
            self.value -= self.memory[number]
        elif name == "jump" or (name == "jump_if_zero" and self.value == 0):
            self.position = number
        elif name not in ("jump_if_zero", "stop"):
            raise ValueError(f"unknown instruction {name!r}")
        return name != "stop"

    def run(self, program: list[Instruction], limit: int = 1000) -> bool:
        """Runs the program. Returns False if it has not stopped after `limit` steps."""
        for _ in range(limit):
            if not self.step(program):
                return True
        return False


#: sections
