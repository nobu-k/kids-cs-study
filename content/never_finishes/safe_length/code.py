def safe_length(symbols: int, guesses_per_second: int, years: int) -> int:
    """Returns the shortest length for which guessing takes at least `years` years.

    The passwords consist of `symbols` different symbols, at least 2.
    """
    #: begin
    guesses = guesses_per_second * 60 * 60 * 24 * 365 * years
    length = 1
    passwords = symbols
    while passwords < guesses:
        length += 1
        passwords *= symbols
    return length
    #: end
