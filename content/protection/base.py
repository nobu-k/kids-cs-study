#: provided digest: a simple hash of a text
def digest(text: str) -> int:
    """Returns a number that belongs to the text. Real systems use a slow function."""
    number = 5381
    for letter in text:
        number = (number * 33 + ord(letter)) % 4294967296
    return number


#: sections
