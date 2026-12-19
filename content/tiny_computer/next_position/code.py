def next_position(self, name: str, number: int) -> int:
    """Returns the position of the instruction after this one."""
    #: begin
    if name == "jump":
        return number
    if name == "jump_if_zero" and self.value == 0:
        return number
    return self.position + 1
    #: end
