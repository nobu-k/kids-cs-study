def test_play_it():
    pattern = small_start()
    size = 44
    top, left = (size - len(pattern)) // 2, (size - len(pattern[0])) // 2
    grid = [[0] * size for _ in range(size)]
    for i, row in enumerate(grid_of(*pattern)):
        grid[top + i][left : left + len(row)] = row
    cells = sum(map(sum, grid))
    for generation in range(101):
        if generation % 2 == 0:
            show_picture(f"Generation {generation}", picture_of(grid))
        if generation < 100:
            grid = next_generation(grid)
    check_equal("at most five cells", cells <= 5, True)
    alive = sum(map(sum, grid))
    check_equal(f"{alive} cells are alive after 100 generations. Is that at least 50?", alive >= 50, True)
