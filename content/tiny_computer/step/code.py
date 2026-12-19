def step(self, program: list[Instruction]) -> bool:
    """Executes the next instruction of the program. Returns False for "stop"."""
    #: begin
    name, number = program[self.position]
    if name == "stop":
        return False
    self.move_data(name, number)
    self.calculate(name, number)
    self.position = self.next_position(name, number)
    return True
    #: end
