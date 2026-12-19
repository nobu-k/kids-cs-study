/// Returns the smallest number of pages per day with which the books take at most `days` days.
fn pages_per_day(books: &[u64], days: u64) -> u64 {
    //: begin
    let mut low = 1;
    let mut high = books.iter().copied().max().unwrap_or(1);
    while low < high {
        let middle = (low + high) / 2;
        // A book that does not fill its last day takes this day, too.
        let needed: u64 = books.iter().map(|book| book.div_ceil(middle)).sum();
        if needed <= days {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    low
    //: end
}
