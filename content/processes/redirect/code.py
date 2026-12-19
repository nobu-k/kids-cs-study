def redirect(words: list[str]) -> tuple[list[str], str | None, str | None]:
    """Returns the command, the input file and the output file."""
    command = []
    files: dict[str, str | None] = {"<": None, ">": None}
    #: begin
    i = 0
    while i < len(words):
        if words[i] in files:
            files[words[i]] = words[i + 1]
            i += 2
        else:
            command.append(words[i])
            i += 1
    #: end
    return command, files["<"], files[">"]
