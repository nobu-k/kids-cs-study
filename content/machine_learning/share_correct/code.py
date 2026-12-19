def share_correct(answers: list[str], labels: list[str]) -> float:
    """Returns the share of the answers that are right, from 0 to 1."""
    #: begin
    correct = sum(answer == label for answer, label in zip(answers, labels))
    return correct / len(answers)
    #: end
