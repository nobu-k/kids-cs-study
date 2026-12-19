def outcome(answers):
    """Returns "commit" if everybody has agreed, and "abort" otherwise."""
    #: begin
    if all(answer == "yes" for answer in answers):
        return "commit"
    return "abort"
    #: end
