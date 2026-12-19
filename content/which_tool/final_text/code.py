def final_text(commands: list[str]) -> list[str]:
    """Returns the words in the text after all commands.

    A command is "undo", "redo", or a word to write at the end of the text.
    """
    #: begin
    words = []
    undone = []
    for command in commands:
        if command == "undo" and words:
            undone.append(words.pop())
        elif command == "redo" and undone:
            words.append(undone.pop())
        elif command not in ("undo", "redo"):
            words.append(command)
            undone.clear()
    return words
    #: end
