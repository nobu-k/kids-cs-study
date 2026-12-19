class Computer:
    """Takes part in elections."""

    def __init__(self) -> None:
        self.election = 0
        # Who has got the vote of this computer in this election, or None.
        self.vote: str | None = None

    def give_vote(self, election: int, candidate: str) -> bool:
        """Returns whether the candidate gets the vote."""
        #: begin
        if election < self.election:
            return False
        if election > self.election:
            self.election = election
            self.vote = None
        if self.vote is None:
            self.vote = candidate
        return self.vote == candidate
        #: end
