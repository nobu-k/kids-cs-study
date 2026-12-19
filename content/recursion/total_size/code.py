def total_size(item):
    """Returns the size of a file or a folder.

    A file is a number, its size. A folder is a list of files and folders.
    """
    #: begin
    if isinstance(item, int):
        return item
    return sum(total_size(child) for child in item)
    #: end
