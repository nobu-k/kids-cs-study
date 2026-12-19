ENDINGS = ["ing", "ed", "es", "s"]


def stem(word: str) -> str:
    """Returns the word without its ending."""
    #: begin
    for ending in ENDINGS:
        if word.endswith(ending) and len(word) - len(ending) >= 3:
            return word[: -len(ending)]
    return word
    #: end
