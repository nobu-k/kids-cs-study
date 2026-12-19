def split_message(text: str, size: int) -> list[tuple[int, str]]:
    """Returns the packets: pairs of a number and a part of the text."""
    #: begin
    starts = range(0, len(text), size)
    return [(number, text[start : start + size]) for number, start in enumerate(starts)]
    #: end
