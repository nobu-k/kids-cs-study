def word_end(text: str, start: int) -> int:
    """Returns the position behind the word that begins at `start`."""
    #: begin
    end = start + 1
    if text[start].isdigit():
        while end < len(text) and (text[end].isdigit() or text[end] == "."):
            end += 1
    elif text[start].isalpha():
        while end < len(text) and text[end].isalpha():
            end += 1
    return end
    #: end
