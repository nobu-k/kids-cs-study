def mine(before: int, text: str, difficulty: int) -> int:
    """Returns the smallest number that makes the fingerprint divisible by `difficulty`."""
    #: begin
    number = 0
    while link(before, f"{text} {number}") % difficulty != 0:
        number += 1
    return number
    #: end
