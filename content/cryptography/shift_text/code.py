def shift_text(text: str, shift: int) -> str:
    """Moves all letters from a to z by `shift` places in the alphabet."""
    #: begin
    result = ""
    for letter in text:
        if "a" <= letter <= "z":
            number = (ord(letter) - ord("a") + shift) % 26
            letter = chr(ord("a") + number)
        result += letter
    return result
    #: end
