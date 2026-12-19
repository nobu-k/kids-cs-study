def run(self, program, limit=1000):
    """Runs the program. Returns False if it has not stopped after `limit` steps."""
    #: begin
    for _ in range(limit):
        if not self.step(program):
            return True
    return False
    #: end
