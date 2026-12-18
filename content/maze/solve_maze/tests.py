BIG_MAZE = """\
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
#########################################"""


def test_the_sample():
    expected = "#######\n#S..# #\n# #.# #\n# #...#\n# ###G#\n#######"
    check_equal("solve_maze(sample)", solve_maze(SAMPLE), expected)


def test_there_is_no_way():
    check_equal('solve_maze("S #G")', solve_maze("S #G"), None)


def test_take_the_shorter_way():
    expected = "    \n ## \nS..G"
    check_equal("the solution", solve_maze("    \n ## \nS  G"), expected)


def test_the_big_maze():
    solution = solve_maze(BIG_MAZE)
    if solution is None:
        raise CheckFailed("solve_maze has not found the way through the big maze")
    print(solution)
    check_equal("the map without the dots", solution.replace(".", " "), BIG_MAZE)
    check_equal("the number of dots", solution.count("."), 127)
