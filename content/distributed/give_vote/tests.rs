fn test_one_vote_for_each_election() {
    let mut computer = Computer::default();
    check_equal("give_vote(1, \"A\")", computer.give_vote(1, "A"), true);
    let result = computer.give_vote(1, "B");
    check_equal("give_vote(1, \"B\") after that", result, false);
}

fn test_the_same_one_asks_again() {
    let mut computer = Computer::default();
    computer.give_vote(1, "A");
    let result = computer.give_vote(1, "A");
    check_equal("give_vote(1, \"A\") for the second time", result, true);
}

fn test_a_new_election() {
    let mut computer = Computer::default();
    computer.give_vote(1, "A");
    check_equal("give_vote(2, \"B\")", computer.give_vote(2, "B"), true);
    check_equal("the election", computer.election, 2);
}

fn test_an_old_election() {
    let mut computer = Computer::default();
    computer.give_vote(5, "A");
    check_equal("give_vote(4, \"B\")", computer.give_vote(4, "B"), false);
    check_equal("give_vote(4, \"A\")", computer.give_vote(4, "A"), false);
}

fn test_two_candidates() {
    let mut computers: [Computer; 5] = Default::default();
    let mut votes = Vec::new();
    for (candidate, count) in [("A", 2), ("B", 5)] {
        for computer in &mut computers[..count] {
            if computer.give_vote(1, candidate) {
                votes.push(candidate);
            }
        }
    }
    let what = "the votes of five computers, and two are faster for A";
    check_equal(what, votes.clone(), vec!["A", "A", "B", "B", "B"]);
    check_equal("the leader", majority(&votes, 5), Some("B"));
}

fn main() {
    run_tests![
        test_one_vote_for_each_election,
        test_the_same_one_asks_again,
        test_a_new_election,
        test_an_old_election,
        test_two_candidates,
    ];
}
