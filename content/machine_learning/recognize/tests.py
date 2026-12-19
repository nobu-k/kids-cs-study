def test_digits_with_mistakes():
    places = random_numbers(40, 35, 3)
    pictures = []
    for digit in range(10):
        cells = list(DIGITS[digit])
        for place in places[4 * digit : 4 * digit + 4]:
            cells[place] = "." if cells[place] == "#" else "#"
        pictures.append("".join(cells))
    for first in (0, 5):
        rows = ["..".join(picture[5 * row : 5 * row + 5] for picture in pictures[first : first + 5]) for row in range(7)]
        show_picture(f"Which digits are these? ({first // 5 + 1} of 2)", rows)
    check_equal("what the program reads", [recognize(picture) for picture in pictures], list(range(10)))


def test_perfect_pictures():
    for digit in range(10):
        check_equal(f"recognize(DIGITS[{digit}])", recognize(DIGITS[digit]), digit)


def test_the_example():
    check_equal("recognize of the picture in the text", recognize(".###.#...#......###.#...##...#.###."), 8)
