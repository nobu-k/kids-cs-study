def fewest_changes(
    letter_a: str, letter_b: str, diagonal: int, above: int, left: int
) -> int:
    """Returns the distance between two words that end with `letter_a` and `letter_b`.

    The other parameters are the distances without both letters, without `letter_a`,
    and without `letter_b`.
    """
    #: begin
    if letter_a == letter_b:
        return diagonal
    return 1 + min(diagonal, above, left)
    #: end
