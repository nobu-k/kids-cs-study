def remove_name(counts, file):
    """Returns the counts after a name is gone. Files without names disappear."""
    counts = dict(counts)
    #: begin
    counts[file] -= 1
    if counts[file] == 0:
        del counts[file]
    #: end
    return counts
