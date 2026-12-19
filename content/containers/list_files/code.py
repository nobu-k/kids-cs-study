def list_files(layers: list[dict[str, str | None]]) -> list[str]:
    """Returns the paths of all files that are visible, sorted."""
    files = set()
    #: begin
    for layer in reversed(layers):
        for path, content in layer.items():
            if content is None:
                files.discard(path)
            else:
                files.add(path)
    #: end
    return sorted(files)
