def check(
    node_count: int, edges: list[tuple[int, int, int]], expected: list[tuple[int, int, int]]
) -> None:
    check_equal(f"spanning_tree({node_count}, {edges})", spanning_tree(node_count, edges), expected)


def test_the_example():
    edges = [(4, 0, 1), (2, 0, 2), (1, 1, 2), (5, 1, 3), (8, 2, 3)]
    check(4, edges, [(1, 1, 2), (2, 0, 2), (5, 1, 3)])


def test_without_a_choice():
    check(3, [(7, 0, 1), (3, 1, 2)], [(3, 1, 2), (7, 0, 1)])


def test_two_cables_between_the_same_houses():
    check(2, [(9, 0, 1), (6, 1, 0)], [(6, 1, 0)])


def test_a_single_house():
    check(1, [], [])


def test_two_groups_that_cannot_be_connected():
    check(4, [(1, 0, 1), (2, 2, 3)], [(1, 0, 1), (2, 2, 3)])


def test_many_houses():
    edges = [((a * 7 + b * 13) % 50 + 1, a, b) for a in range(30) for b in range(a)]
    tree = spanning_tree(30, edges)
    check_equal("the number of chosen edges for 30 nodes", len(tree), 29)
    check_equal("their total price", sum(price for price, _, _ in tree), 78)


def test_the_list_does_not_change():
    edges = [(5, 0, 1), (2, 1, 2)]
    spanning_tree(3, edges)
    check_equal("the edges after spanning_tree", edges, [(5, 0, 1), (2, 1, 2)])
