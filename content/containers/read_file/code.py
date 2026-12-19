def read_file(layers: list[dict[str, str | None]], path: str) -> str | None:
    """Returns the content of a file, as seen from the top layer."""
    #: begin
    for layer in layers:
        if path in layer:
            return layer[path]
    return None
    #: end
