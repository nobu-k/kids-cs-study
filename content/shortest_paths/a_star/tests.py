def grid(rows: list[str]) -> tuple[Graph, int, int, list[int]]:
    """Creates a graph from a map: S is the start, G the goal, and # an obstacle.

    Returns the graph, the start, the goal and the estimates.
    """
    height, width = len(rows), len(rows[0])
    places = {rows[y][x]: (y, x) for y in range(height) for x in range(width)}
    graph = Graph(height * width)
    estimates = []
    for y in range(height):
        for x in range(width):
            estimates.append(abs(y - places["G"][0]) + abs(x - places["G"][1]))
            for y2, x2 in [(y, x + 1), (y + 1, x), (y, x - 1), (y - 1, x)]:
                if 0 <= y2 < height and 0 <= x2 < width and "#" not in (rows[y][x], rows[y2][x2]):
                    graph.add_edge(y * width + x, y2 * width + x2, 1)
    start, goal = (y * width + x for y, x in (places["S"], places["G"]))
    return graph, start, goal, estimates


def test_go_straight_to_the_goal():
    g, start, goal, estimates = grid([
        ".......",
        "..S..G.",
        ".......",
    ])
    distance, visited = g.a_star(start, goal, estimates)
    check_equal("the distance", distance, 3)
    check_equal("the visited nodes", visited, [9, 10, 11, 12])


def test_go_around_an_obstacle():
    g, start, goal, estimates = grid([
        "...#....",
        ".S.#.G..",
        "...#....",
        "........",
    ])
    distance, visited = g.a_star(start, goal, estimates)
    check_equal("the distance", distance, 8)
    check_equal("the last visited node", visited[-1], goal)
    check_equal("the number of different visited nodes", len(set(visited)), len(visited))


def test_the_goal_cannot_be_reached():
    g, start, goal, estimates = grid([
        "S.#.",
        "..#G",
    ])
    distance, visited = g.a_star(start, goal, estimates)
    check_equal("the distance", distance, None)
    check_equal("the visited nodes (sorted by the test)", sorted(visited), [0, 1, 4, 5])


def test_different_weights():
    distance, visited = sample().a_star(0, 3, [7, 5, 6, 0])
    check_equal("the distance", distance, 8)
    check_equal("the visited nodes", visited, [0, 2, 1, 3])


def test_without_a_good_estimate():
    g = many_roads()
    for goal, expected in enumerate(distances_by_trying(g, 0)):
        distance, _ = g.a_star(0, goal, [0] * 60)
        check_equal(f"the distance of {goal}", distance, expected)


def test_start_and_goal_are_the_same():
    check_equal("g.a_star(2, 2, ...)", sample().a_star(2, 2, [0] * 4), (0, [2]))
