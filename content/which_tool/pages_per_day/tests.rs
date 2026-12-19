#[track_caller]
fn check(books: &[u64], days: u64, expected: u64) {
    check_equal(
        &format!("pages_per_day({books:?}, {days})"),
        pages_per_day(books, days),
        expected,
    );
}

fn test_thirty_pages() {
    check(&[30, 110, 70, 60], 10, 30);
}

fn test_the_example() {
    check(&[30, 110, 70, 60], 8, 37);
}

fn test_one_book() {
    check(&[100], 4, 25);
    check(&[101], 4, 26);
}

fn test_as_many_days_as_books() {
    check(&[30, 110, 70, 60], 4, 110);
}

fn test_more_days_than_pages() {
    check(&[3, 2], 20, 1);
}

fn test_extremely_long_books() {
    let books: Vec<u64> = (0..30)
        .map(|number| 200_000_000 + 500_000 * number)
        .collect();
    check_fast("pages_per_day with books of 200,000,000 pages", || {
        check_equal(
            "the pages per day for 30 books of 200,000,000 pages in 60 days",
            pages_per_day(&books, 60),
            107_250_000,
        );
    });
}

fn main() {
    run_tests![
        test_thirty_pages,
        test_the_example,
        test_one_book,
        test_as_many_days_as_books,
        test_more_days_than_pages,
        test_extremely_long_books,
    ];
}
