def receive(own: int, message: int) -> int:
    """Returns the counter after receiving a message with this time."""
    #: begin
    return max(own, message) + 1
    #: end
