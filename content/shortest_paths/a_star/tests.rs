/// Creates a graph from a map: S is the start, G the goal, and # an obstacle.
/// Returns the graph, the start, the goal and the estimates.
fn grid(rows: &[&str]) -> (Graph, usize, usize, Vec<i64>) {
    let width = rows[0].len();
    let cells: Vec<char> = rows.iter().flat_map(|row| row.chars()).collect();
    let find = |wanted| cells.iter().position(|&cell| cell == wanted).unwrap();
    let (start, goal) = (find('S'), find('G'));
    // The number of steps between two cells without obstacles.
    let steps =
        |a: usize, b: usize| (a / width).abs_diff(b / width) + (a % width).abs_diff(b % width);
    let mut graph = Graph::new(cells.len());
    for a in 0..cells.len() {
        for b in [a + 1, a + width, a.wrapping_sub(1), a.wrapping_sub(width)] {
            if b < cells.len() && steps(a, b) == 1 && cells[a] != '#' && cells[b] != '#' {
                graph.add_edge(a, b, 1);
            }
        }
    }
    let estimates = (0..cells.len()).map(|a| steps(a, goal) as i64).collect();
    (graph, start, goal, estimates)
}

fn test_go_straight_to_the_goal() {
    let (g, start, goal, estimates) = grid(&[
        ".......", //
        "..S..G.", //
        ".......",
    ]);
    let (distance, visited) = g.a_star(start, goal, &estimates);
    check_equal("the distance", distance, Some(3));
    check_equal("the visited nodes", visited, vec![9, 10, 11, 12]);
}

fn test_go_around_an_obstacle() {
    let (g, start, goal, estimates) = grid(&[
        "...#....", //
        ".S.#.G..", //
        "...#....", //
        "........",
    ]);
    let (distance, mut visited) = g.a_star(start, goal, &estimates);
    check_equal("the distance", distance, Some(8));
    check_equal("the last visited node", visited.last(), Some(&goal));
    let count = visited.len();
    visited.sort();
    visited.dedup();
    let what = "the number of different visited nodes";
    check_equal(what, visited.len(), count);
}

fn test_the_goal_cannot_be_reached() {
    let (g, start, goal, estimates) = grid(&["S.#.", "..#G"]);
    let (distance, mut visited) = g.a_star(start, goal, &estimates);
    visited.sort();
    check_equal("the distance", distance, None);
    let what = "the visited nodes (sorted by the test)";
    check_equal(what, visited, vec![0, 1, 4, 5]);
}

fn test_different_weights() {
    let (distance, visited) = sample().a_star(0, 3, &[7, 5, 6, 0]);
    check_equal("the distance", distance, Some(8));
    check_equal("the visited nodes", visited, vec![0, 2, 1, 3]);
}

fn test_without_a_good_estimate() {
    let g = many_roads();
    for (goal, expected) in distances_by_trying(&g, 0).into_iter().enumerate() {
        let (distance, _) = g.a_star(0, goal, &[0; 60]);
        check_equal(&format!("the distance of {goal}"), distance, expected);
    }
}

fn test_start_and_goal_are_the_same() {
    let result = sample().a_star(2, 2, &[0; 4]);
    check_equal("g.a_star(2, 2, ...)", result, (Some(0), vec![2]));
}

fn main() {
    run_tests![
        test_go_straight_to_the_goal,
        test_go_around_an_obstacle,
        test_the_goal_cannot_be_reached,
        test_different_weights,
        test_without_a_good_estimate,
        test_start_and_goal_are_the_same,
    ];
}
