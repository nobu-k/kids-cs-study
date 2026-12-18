const BIG_MAZE: &str = "\
#########################################
#S#           #       #     #     #     #
# ####### # ### # ### # # # ### # # # # #
#   #     # #   # #   # # #   # #   # # #
### # ##### # ### # ##### ### ##### # ###
#   #   #   # #   # #     #   #   # #   #
# ##### ##### # ### # # ##### # # ##### #
#     # #     # #   # #     #   #     # #
##### # # ##### # ####### # ### ##### # #
# #   #       # # #     # # #       #   #
# # ### ####### # ### # # # # # ####### #
#   #     #     #     #   # # # #       #
# ##### ### ############# # ### # #######
#     # #   # #   #     # #   # #   #   #
##### ### ### # # # ### # ### # ### ### #
#         #     #     #       #        G#
#########################################";

fn test_the_sample() {
    let expected = "#######\n#S..# #\n# #.# #\n# #...#\n# ###G#\n#######";
    check_equal(
        "solve_maze(sample)",
        solve_maze(SAMPLE),
        Some(expected.to_string()),
    );
}

fn test_there_is_no_way() {
    check_equal("solve_maze(\"S #G\")", solve_maze("S #G"), None);
}

fn test_take_the_shorter_way() {
    let expected = "    \n ## \nS..G";
    let solution = solve_maze("    \n ## \nS  G");
    check_equal("the solution", solution, Some(expected.to_string()));
}

fn test_the_big_maze() {
    let solution = solve_maze(BIG_MAZE);
    let solution = solution.expect("solve_maze has not found the way through the big maze");
    println!("{solution}");
    let without_dots = solution.replace('.', " ");
    check_equal("the map without the dots", without_dots.as_str(), BIG_MAZE);
    check_equal("the number of dots", solution.matches('.').count(), 127);
}

fn main() {
    run_tests![
        test_the_sample,
        test_there_is_no_way,
        test_take_the_shorter_way,
        test_the_big_maze,
    ];
}
