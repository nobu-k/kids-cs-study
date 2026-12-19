def transfer_steps(source, target):
    """Returns the steps that lock both accounts and unlock them again."""
    #: begin
    first, second = sorted([source, target])
    return [("lock", first), ("lock", second), ("unlock", second), ("unlock", first)]
    #: end
