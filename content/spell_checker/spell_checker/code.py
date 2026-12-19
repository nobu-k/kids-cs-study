def check_text(text, root, ranks):
    """Returns the suggestions for each word that is not in the dictionary `ranks`."""
    #: begin
    return {word: suggest(word, root, ranks) for word in unknown_words(text, ranks)}
    #: end
