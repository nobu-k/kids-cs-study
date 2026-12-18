def test_matrix_of_one_edge():
    g = graph_with([[], [0]])
    check_equal("g.to_matrix()", g.to_matrix(), [[False, False], [True, False]])


def test_matrix_without_edges():
    check_equal("g.to_matrix()", Graph(2).to_matrix(), [[False, False], [False, False]])


def test_matrix_of_the_sample():
    table = sample().to_matrix()
    edges = [(0, 1), (0, 2), (1, 3), (1, 4), (2, 4), (4, 3)]
    for a in range(5):
        for b in range(5):
            check_equal(f"table[{a}][{b}]", table[a][b], (a, b) in edges)
