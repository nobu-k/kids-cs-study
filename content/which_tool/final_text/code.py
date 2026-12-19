def final_text(commands):
    """Returns the words in the text after all commands.

    A command is "undo", "redo", or a word to write at the end of the text.
    """
    #: begin
    words = []
    undone = []
    for command in commands:
        if command == "undo":
            if words:
                undone.append(words.pop())
        elif command == "redo":
            if undone:
                words.append(undone.pop())
        else:
            words.append(command)
            undone.clear()
    return words
    #: end
