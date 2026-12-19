fn test_digits_with_mistakes() {
    let places = random_numbers(40, 35, 3);
    let mut pictures = Vec::new();
    for digit in 0..10 {
        let mut cells: Vec<char> = DIGITS[digit].chars().collect();
        for &place in &places[4 * digit..4 * digit + 4] {
            cells[place] = if cells[place] == '#' { '.' } else { '#' };
        }
        pictures.push(String::from_iter(cells));
    }
    for (number, half) in pictures.chunks(5).enumerate() {
        let part = |row: usize, picture: &String| picture[5 * row..5 * row + 5].to_owned();
        let row = |row| {
            half.iter()
                .map(|one| part(row, one))
                .collect::<Vec<_>>()
                .join("..")
        };
        let rows: Vec<String> = (0..7).map(row).collect();
        show_picture(
            &format!("Which digits are these? ({} of 2)", number + 1),
            &rows,
        );
    }
    let result: Vec<usize> = pictures.iter().map(|picture| recognize(picture)).collect();
    check_equal("what the program reads", result, (0..10).collect());
}

fn test_perfect_pictures() {
    for (digit, picture) in DIGITS.iter().enumerate() {
        check_equal(
            &format!("recognize(DIGITS[{digit}])"),
            recognize(picture),
            digit,
        );
    }
}

fn test_the_example() {
    let result = recognize(".###.#...#......###.#...##...#.###.");
    check_equal("recognize of the picture in the text", result, 8);
}

fn main() {
    run_tests![
        test_digits_with_mistakes,
        test_perfect_pictures,
        test_the_example,
    ];
}
