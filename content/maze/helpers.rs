/// The maze from the description of parse_maze.
const SAMPLE: &str = "\
#######
#S  # #
# # # #
# #   #
# ###G#
#######";

/// Creates a maze for the tests.
fn maze_of(text: &str) -> Maze {
    text.split('\n')
        .map(|line| line.chars().collect())
        .collect()
}
