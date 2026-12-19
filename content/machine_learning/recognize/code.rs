const DIGITS: [&str; 10] = [
    ".###.#...##..###.#.###..##...#.###.",
    "..#...##....#....#....#....#...###.",
    ".###.#...#....#...#...#...#...#####",
    "#####...#...#.....#.....##...#.###.",
    "...#...##..#.#.#..#.#####...#....#.",
    "######....####.....#....##...#.###.",
    "..##..#...#....####.#...##...#.###.",
    "#####....#...#...#...#....#....#...",
    ".###.#...##...#.###.#...##...#.###.",
    ".###.#...##...#.####....#...#..##..",
];

/// Returns the digit that is most similar to the picture.
fn recognize(picture: &str) -> usize {
    //: begin
    let differences = |&digit: &usize| {
        let pairs = picture.chars().zip(DIGITS[digit].chars());
        pairs.filter(|(a, b)| a != b).count()
    };
    (0..10).min_by_key(differences).unwrap()
    //: end
}
