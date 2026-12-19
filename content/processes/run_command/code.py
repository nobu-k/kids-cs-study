def run_command(words: list[str], lines: list[str]) -> list[str]:
    """Returns the lines that a command prints when it reads these lines."""
    match words:
        case ["grep", text]:
            return [line for line in lines if text in line]
        #: bug
        # TODO: add the cases for sort, head and uniq
        #: begin
        case ["sort"]:
            return sorted(lines)
        case ["head", count]:
            return lines[: int(count)]
        case ["uniq"]:
            return [line for i, line in enumerate(lines) if i == 0 or line != lines[i - 1]]
        #: end
    return lines
