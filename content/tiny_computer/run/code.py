def run(self, program: list[Instruction], limit: int = 1000) -> bool:
    """Runs the program. Returns False if it has not stopped after `limit` steps."""
    #: begin
    for _ in range(limit):
        if not self.step(program):
            return True
    return False
    #: end
