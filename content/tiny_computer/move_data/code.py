def move_data(self, name: str, number: int) -> None:
    """Executes "set", "load", "store" and "print"."""
    #: begin
    if name == "set":
        self.value = number
    elif name == "load":
        self.value = self.memory[number]
    elif name == "store":
        self.memory[number] = self.value
    elif name == "print":
        self.output.append(self.value)
    #: end
