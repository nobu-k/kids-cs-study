def count_sends(wire):
    """Sends a packet until it is confirmed. Returns how often it was sent."""
    #: begin
    count = 1
    while not (wire() and wire()):
        count += 1
    return count
    #: end
