CHAMPION = {
    ("A", "_"): ("1", 1, "B"),
    ("A", "1"): ("1", -1, "B"),
    ("B", "_"): ("1", -1, "A"),
    ("B", "1"): ("_", -1, "C"),
    ("C", "_"): ("1", 1, "end"),
    ("C", "1"): ("1", -1, "D"),
    ("D", "_"): ("1", 1, "D"),
    ("D", "1"): ("_", 1, "A"),
}


def test_the_champion():
    rows = history(CHAMPION, 14)
    picture = [["o" if cell == "1" else "." for cell in row] for row in rows]
    show_picture("The tape of the busy beaver, from the first step to the last one", picture)
    check_equal("the number of steps", len(rows), 107)
    check_equal("the ones at the end", "".join(rows[-1]).count("1"), 13)


def test_two_steps():
    rules = {("A", "_"): ("1", 1, "B"), ("B", "_"): ("1", 1, "C")}
    result = ["".join(row) for row in history(rules, 2)]
    check_equal("history of a machine with two rules", result, ["__1__", "__11_"])
