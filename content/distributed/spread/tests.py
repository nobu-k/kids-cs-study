def test_a_thousand_computers():
    size, number = 32, 1
    informed = {500}
    for round in range(30):
        rows = [["o" if size * i + j in informed else "2" for j in range(size)] for i in range(size)]
        show_picture(f"Round {round}: {len(informed)} computers know it", rows)
        if len(informed) == size * size:
            break
        calls = []
        for _ in range(size * size):
            number = number * 1103515245 + 12345 & 0x7FFFFFFF
            calls.append((number >> 12) % (size * size))
        informed = spread(informed, calls) or set()
    check_equal("the number of informed computers at the end", len(informed), size * size)


def test_one_round():
    check_equal("spread({0, 1}, [2, 3, 4, 5, 0, 0])", spread({0, 1}, [2, 3, 4, 5, 0, 0]), {0, 1, 2, 3})


def test_not_in_the_same_round():
    # 0 tells 1. But 1 tells 2 only in the next round.
    check_equal("spread({0}, [1, 2, 0])", spread({0}, [1, 2, 0]), {0, 1})


def test_everybody_calls_the_same():
    check_equal("spread({0, 1, 2}, [2, 2, 2, 2])", spread({0, 1, 2}, [2, 2, 2, 2]), {0, 1, 2})
