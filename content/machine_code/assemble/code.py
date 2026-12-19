def assemble(lines):
    """Returns the program for the lines, as a list of pairs."""
    labels = find_labels(lines)
    #: begin
    program = []
    for line in lines:
        if not line.endswith(":"):
            name, _, word = line.partition(" ")
            number = labels[word] if word in labels else int(word or 0)
            program.append((name, number))
    return program
    #: end
