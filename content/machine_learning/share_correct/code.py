def share_correct(answers, labels):
    """Returns the share of the answers that are right, from 0 to 1."""
    #: begin
    correct = sum(answer == label for answer, label in zip(answers, labels))
    return correct / len(answers)
    #: end
