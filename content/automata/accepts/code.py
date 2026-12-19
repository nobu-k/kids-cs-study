def accepts(
    table: dict[tuple[str, str], str], start: str, accepting: list[str], text: str
) -> bool:
    """Returns whether the automaton says yes to the text."""
    #: begin
    state = start
    for character in text:
        state = table[(state, character)]
    return state in accepting
    #: end
