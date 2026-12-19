def parse_factor(words):
    """Takes a factor from the front of `words` and returns its tree."""
    #: begin
    if not words:
        raise ValueError("the input ends too early")
    word = words.pop(0)
    if word[0].isdigit():
        return Number(float(word))
    if word[0].isalpha():
        return Name(word)
    if word != "(":
        raise ValueError(f"{word} is not expected here")
    result = parse_sum(words)
    if not words or words.pop(0) != ")":
        raise ValueError("a ) is missing")
    return result
    #: end
