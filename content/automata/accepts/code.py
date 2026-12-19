def accepts(table, start, accepting, text):
    """Returns whether the automaton says yes to the text."""
    #: begin
    state = start
    for character in text:
        state = table[(state, character)]
    return state in accepting
    #: end
