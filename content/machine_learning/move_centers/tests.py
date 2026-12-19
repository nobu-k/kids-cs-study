def test_three_groups():
    numbers = random_numbers(360, 19, 4)
    places = [(12, 12), (36, 16), (22, 36)]
    points = []
    for i in range(0, 360, 4):
        cx, cy = places[i // 4 % 3]
        points.append((cx + (numbers[i] + numbers[i + 1]) / 2 - 9, cy + (numbers[i + 2] + numbers[i + 3]) / 2 - 9))
    centers: list[Point] = [(3, 44), (8, 45), (44, 40)]
    for round in range(10):
        rows = [["."] * SIZE for _ in range(SIZE)]
        for x, y in points:
            rows[int(y)][int(x)] = "rgb"[nearest_center(centers, (x, y))]
        for x, y in centers:
            for dx, dy in ((0, 0), (1, 0), (0, 1), (1, 1)):
                rows[min(int(y) + dy, SIZE - 1)][min(int(x) + dx, SIZE - 1)] = "#"
        show_picture(f"Round {round}", rows)
        centers = move_centers(points, centers) or centers
    far = [min((x - cx) ** 2 + (y - cy) ** 2 for x, y in centers) > 9 for cx, cy in places]
    check_equal("Is a group without a center near it?", any(far), False)


def test_one_round():
    points: list[Point] = [(1, 1), (3, 1), (2, 4), (10, 10), (12, 10)]
    check_close("move_centers(points, [(0, 0), (9, 9)])", move_centers(points, [(0, 0), (9, 9)]), [(2, 2), (11, 10)])


def test_a_center_without_points():
    check_close("move_centers([(1, 1), (3, 3)], [(2, 1), (50, 50)])", move_centers([(1, 1), (3, 3)], [(2, 1), (50, 50)]), [(2, 2), (50, 50)])
