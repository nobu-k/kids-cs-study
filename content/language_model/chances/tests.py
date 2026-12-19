def test_a_film_of_the_temperature():
    for temperature in (0.2, 0.4, 0.7, 1, 1.5, 2, 3, 5, 10, 50):
        heights = [round(30 * chance) for chance in chances([2, 1.5, 1, 0.5, 0], temperature) or [0] * 5]
        rows = [["."] * 34 for _ in range(31)]
        for i, height in enumerate(heights):
            for y in range(height + 1):
                for x in range(5):
                    rows[30 - y][7 * i + x] = "rgbyo"[i]
        show_picture(f"The chances of five words at the temperature {temperature}", rows)
    check_close("the sum of all chances", sum(chances([2, 1.5, 1, 0.5, 0], 1)), 1)


def test_equal_scores():
    check_close("chances([3, 3], 1)", chances([3, 3], 1), [0.5, 0.5])


def test_the_example():
    result = [round(100 * chance) for chance in chances([2, 1, 0], 1)]
    check_equal("chances([2, 1, 0], 1) in percent", result, [67, 24, 9])
    result = [round(100 * chance) for chance in chances([2, 1, 0], 5)]
    check_equal("chances([2, 1, 0], 5) in percent", result, [40, 33, 27])
