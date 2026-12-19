def link(before, text):
    """Returns the fingerprint of a text and the fingerprint before it."""
    return fingerprint(f"{before} {text}")


def first_wrong_block(blocks):
    """Returns the position of the first block with a wrong fingerprint, or None."""
    #: begin
    before = 0
    for position, (text, stored) in enumerate(blocks):
        if link(before, text) != stored:
            return position
        before = stored
    return None
    #: end
