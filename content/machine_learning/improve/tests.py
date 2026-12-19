def test_learn_a_line():
    numbers = random_numbers(40, 1000, 8)
    points = [(i / 20, 0.6 * i / 10 - 0.4 + numbers[i + 20] / 2500) for i in range(20)]
    a, b = -1, 1
    for step in range(121):
        if step % 6 == 0:
            rows = [["."] * 60 for _ in range(40)]
            for column in range(60):
                y = a * column / 60 + b
                if 0 <= (1 - y) * 40 < 40:
                    rows[int((1 - y) * 40)][column] = "o"
            for x, y in points:
                rows[int(min(max((1 - y) * 40, 0), 39))][int(x * 60)] = "b"
            show_picture(f"After {step} steps, the error is {mean_error(points, a, b):.4f}", rows)
        a, b = improve(points, a, b, 0.3) or (a, b)
    check_equal("Is the error less than 0.02 at the end?", mean_error(points, a, b) < 0.02, True)


def test_one_step():
    check_close("improve([(1, 4), (2, 2)], 2, 1, 0.1)", improve([(1, 4), (2, 2)], 2, 1, 0.1), (1.5, 0.8))


def test_at_the_lowest_place():
    check_close("improve([(0, 1), (1, 3)], 2, 1, 0.1)", improve([(0, 1), (1, 3)], 2, 1, 0.1), (2, 1))
