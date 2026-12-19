def is_palindrome(letters):
    """Returns whether the text reads the same in both directions."""
    #: begin
    if len(letters) < 2:
        return True
    return letters[0] == letters[-1] and is_palindrome(letters[1:-1])
    #: end
