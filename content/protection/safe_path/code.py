def safe_path(path):
    """Returns the parts of the path, or None if it leaves the folder."""
    #: begin
    parts = []
    for part in path.split("/"):
        if part == "..":
            if not parts:
                return None
            parts.pop()
        elif part not in ("", "."):
            parts.append(part)
    return parts
    #: end
