def check(low: int, high: int, expected: list[int]) -> None:
    prices = [5, 7, 12, 30, 30, 99]
    check_equal(f"between({prices}, {low}, {high})", between(prices, low, high), expected)


def test_the_example():
    check(10, 50, [12, 30, 30])


def test_the_limits_belong_to_it():
    check(7, 30, [7, 12, 30, 30])
    check(5, 5, [5])


def test_nothing_fits():
    check(13, 29, [])
    check(100, 200, [])


def test_it_is_fast():
    prices = list(range(0, 2000000, 2))

    def ask() -> None:
        for low in range(0, 1000000, 100):
            between(prices, low, low + 10)

    check_fast("asking 10000 questions about a million prices", ask)
