def encode(text, codes):
    """Returns the codes of all letters in `text`, one after the other."""
    #: begin
    return "".join(codes[letter] for letter in text)
    #: end
