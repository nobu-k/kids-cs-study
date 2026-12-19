def transfer_steps(source: int, target: int) -> list[Step]:
    """Returns the steps that lock both accounts and unlock them again."""
    #: begin
    first, second = sorted([source, target])
    return [("lock", first), ("lock", second), ("unlock", second), ("unlock", first)]
    #: end
