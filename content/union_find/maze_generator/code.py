import random

WIDTH = 20
HEIGHT = 10

walls = all_walls(WIDTH, HEIGHT)
random.shuffle(walls)
opened = open_walls(WIDTH * HEIGHT, walls)

print('print(solve_maze("""' + "\\")
print("\n".join(draw_maze(WIDTH, HEIGHT, opened)) + '"""))')
