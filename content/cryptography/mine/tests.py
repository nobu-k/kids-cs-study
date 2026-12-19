def check(difficulty: int) -> None:
    number = mine(0, "Ana pays Ben 5", difficulty)
    print(f"      difficulty {difficulty}: found after {number + 1} attempts")
    rest = link(0, f"Ana pays Ben 5 {number}") % difficulty
    check_equal(f"the remainder for the number {number} and the difficulty {difficulty}", rest, 0)
    smaller = any(link(0, f"Ana pays Ben 5 {other}") % difficulty == 0 for other in range(number))
    check_equal("Is there a smaller number?", smaller, False)


def test_easy():
    check(1)
    check(10)


def test_harder():
    check(100)
    check(1000)


def test_the_block_before_matters():
    one, other = mine(1, "Ana pays Ben 5", 1000), mine(2, "Ana pays Ben 5", 1000)
    check_equal("Are the numbers after two different blocks different?", one != other, True)
