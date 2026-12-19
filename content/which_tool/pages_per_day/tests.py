def check(books: list[int], days: int, expected: int) -> None:
    check_equal(f"pages_per_day({books}, {days})", pages_per_day(books, days), expected)


def test_thirty_pages():
    check([30, 110, 70, 60], 10, 30)


def test_the_example():
    check([30, 110, 70, 60], 8, 37)


def test_one_book():
    check([100], 4, 25)
    check([101], 4, 26)


def test_as_many_days_as_books():
    check([30, 110, 70, 60], 4, 110)


def test_more_days_than_pages():
    check([3, 2], 20, 1)


def test_extremely_long_books():
    books = [1600000 + 4000 * number for number in range(30)]
    check_fast("pages_per_day with books of 1,600,000 pages", lambda: pages_per_day(books, 60))
    check_equal("the pages per day for 30 books of 1,600,000 pages in 60 days", pages_per_day(books, 60), 858000)
