def test_one_vote_for_each_election():
    computer = Computer()
    check_equal("give_vote(1, 'A')", computer.give_vote(1, "A"), True)
    check_equal("give_vote(1, 'B') after that", computer.give_vote(1, "B"), False)


def test_the_same_one_asks_again():
    computer = Computer()
    computer.give_vote(1, "A")
    check_equal("give_vote(1, 'A') for the second time", computer.give_vote(1, "A"), True)


def test_a_new_election():
    computer = Computer()
    computer.give_vote(1, "A")
    check_equal("give_vote(2, 'B')", computer.give_vote(2, "B"), True)
    check_equal("the election", computer.election, 2)


def test_an_old_election():
    computer = Computer()
    computer.give_vote(5, "A")
    check_equal("give_vote(4, 'B')", computer.give_vote(4, "B"), False)
    check_equal("give_vote(4, 'A')", computer.give_vote(4, "A"), False)


def test_two_candidates():
    computers = [Computer() for _ in range(5)]
    votes = ["A" for computer in computers[:2] if computer.give_vote(1, "A")]
    votes += ["B" for computer in computers if computer.give_vote(1, "B")]
    check_equal("the votes of five computers, and two are faster for A", sorted(votes), ["A", "A", "B", "B", "B"])
    check_equal("the leader", majority(votes, 5), "B")
