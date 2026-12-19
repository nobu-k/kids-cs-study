def total_size(folders, sizes, name):
    """Returns the size of a file, or of everything in a folder."""
    #: begin
    if name in sizes:
        return sizes[name]
    return sum(total_size(folders, sizes, inner) for inner in folders[name])
    #: end
