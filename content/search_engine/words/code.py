def words(text: str) -> list[str]:
    """Returns the words of a text in small letters."""
    #: begin
    letters = [c if c.isalnum() else " " for c in text.lower()]
    return "".join(letters).split()
    #: end
