def choose_frame(used, hand):
    """Returns the frame that has to go, and the bits afterwards."""
    used = list(used)
    #: begin
    while used[hand]:
        used[hand] = False
        hand = (hand + 1) % len(used)
    #: end
    return hand, used
