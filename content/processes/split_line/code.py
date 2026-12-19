def split_line(line: str) -> list[str]:
    """Returns the words of a line. Quotation marks keep words together."""
    words = [""]
    quoted = False
    #: begin
    for letter in line:
        if letter == '"':
            quoted = not quoted
        elif letter == " " and not quoted:
            words.append("")
        else:
            words[-1] += letter
    #: end
    return [word for word in words if word != ""]
