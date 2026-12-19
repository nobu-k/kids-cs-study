from collections.abc import Callable


def count_sends(wire: Callable[[], bool]) -> int:
    """Sends a packet until it is confirmed. Returns how often it was sent."""
    #: begin
    count = 1
    while not (wire() and wire()):
        count += 1
    return count
    #: end
