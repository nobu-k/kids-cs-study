def choose(followers, number):
    """Returns the word at this place. The followers are pairs of a word and its count."""
    #: begin
    for word, count in followers:
        if number < count:
            return word
        number -= count
    #: end
