def is_one_step(a: str, b: str) -> bool:
    """Returns True if the words have the same length and differ in exactly one letter."""
    #: begin
    if len(a) != len(b):
        return False
    differences = 0
    for i in range(len(a)):
        if a[i] != b[i]:
            differences += 1
    return differences == 1
    #: end
