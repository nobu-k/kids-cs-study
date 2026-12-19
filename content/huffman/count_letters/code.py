def count_letters(text):
    """Returns how often each letter occurs in `text`."""
    #: begin
    counts = {}
    for letter in text:
        counts[letter] = counts.get(letter, 0) + 1
    return counts
    #: end
