def calculate(self, name, number):
    """Executes "add" and "subtract"."""
    #: begin
    if name == "add":
        self.value += self.memory[number]
    elif name == "subtract":
        self.value -= self.memory[number]
    #: end
