def test_the_sample():
    expected = [
        [0, 3, 1, 8],
        [None, 0, None, 5],
        [None, 2, 0, 7],
        [None, None, None, 0],
    ]
    check_equal("g.all_distances()", sample().all_distances(), expected)


def test_several_stopovers():
    # The only way from 0 to 1 leads through 3 and 2.
    g = graph_of(4, [(0, 3, 1), (3, 2, 1), (2, 1, 1)])
    check_equal("the distances from 0", g.all_distances()[0], [0, 3, 2, 1])


def test_no_edges():
    check_equal("g.all_distances()", Graph(2).all_distances(), [[0, None], [None, 0]])


def test_negative_weights():
    g = graph_of(3, [(0, 1, 2), (0, 2, 3), (2, 1, -2)])
    check_equal("g.all_distances()", g.all_distances(), [[0, 1, 3], [None, 0, None], [None, -2, 0]])


def test_a_circle():
    g = graph_of(5, [(a, (a + 1) % 5, 1) for a in range(5)])
    table = g.all_distances()
    for a in range(5):
        for b in range(5):
            check_equal(f"table[{a}][{b}]", table[a][b], (b - a) % 5)
