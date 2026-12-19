/// Takes part in elections.
#[derive(Default)]
struct Computer {
    election: u32,
    /// Who has got the vote of this computer in this election.
    vote: Option<&'static str>,
}

impl Computer {
    /// Returns whether the candidate gets the vote.
    fn give_vote(&mut self, election: u32, candidate: &'static str) -> bool {
        //: begin
        if election < self.election {
            return false;
        }
        if election > self.election {
            self.election = election;
            self.vote = None;
        }
        *self.vote.get_or_insert(candidate) == candidate
        //: end
    }
}
