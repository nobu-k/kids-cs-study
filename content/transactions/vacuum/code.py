def vacuum(versions, oldest):
    """Returns the versions that a running transaction may still see."""
    #: begin
    first = 0
    for i, (written, _) in enumerate(versions):
        if written <= oldest:
            first = i
    return versions[first:]
    #: end
