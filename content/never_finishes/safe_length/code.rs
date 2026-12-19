/// Returns the shortest length for which guessing takes at least `years` years. The
/// passwords consist of `symbols` different symbols, at least 2.
fn safe_length(symbols: u128, guesses_per_second: u128, years: u128) -> u32 {
    //: begin
    let guesses = guesses_per_second * 60 * 60 * 24 * 365 * years;
    let mut length = 1;
    let mut passwords = symbols;
    while passwords < guesses {
        length += 1;
        passwords *= symbols;
    }
    length
    //: end
}
