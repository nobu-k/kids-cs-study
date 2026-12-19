def mode_text(mode: int) -> str:
    """Returns the nine bits of a mode as a text such as rwxr-x---."""
    #: begin
    text = ""
    for i, letter in enumerate("rwxrwxrwx"):
        text += letter if mode >> (8 - i) & 1 else "-"
    return text
    #: end
