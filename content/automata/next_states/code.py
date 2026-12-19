def next_states(table, states, character):
    """Returns all states that the character leads to."""
    #: begin
    result = set()
    for state in states:
        result.update(table.get((state, character), []))
    return result
    #: end


def accepts_any(table, start, accepting, text):
    """Returns whether one of the possible ways ends in the accepting state."""
    states = {start}
    for character in text:
        states = next_states(table, states, character)
    return accepting in states
