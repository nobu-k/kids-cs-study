def calculate(self, name: str, number: int) -> None:
    """Executes "add" and "subtract"."""
    #: begin
    if name == "add":
        self.value += self.memory[number]
    elif name == "subtract":
        self.value -= self.memory[number]
    #: end
