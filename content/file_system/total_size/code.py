def total_size(folders: dict[str, list[str]], sizes: dict[str, int], name: str) -> int:
    """Returns the size of a file, or of everything in a folder."""
    #: begin
    if name in sizes:
        return sizes[name]
    return sum(total_size(folders, sizes, inner) for inner in folders[name])
    #: end
