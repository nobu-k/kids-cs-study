const SIZE: i32 = 24;

/// Calls a function for each cell of a picture, from -12 to 11.
fn draw(bit: fn(i32, i32) -> bool) -> Vec<u8> {
    let half = SIZE / 2;
    let row = |y| (-half..half).map(move |x| bit(x, y) as u8);
    (-half..half).flat_map(row).collect()
}

/// A face: a circle with two eyes and a mouth.
fn face() -> Vec<u8> {
    draw(|x, y| {
        let square = x * x + y * y;
        let eyes = (x.abs() - 4).abs() < 2 && y > -6 && y < -1;
        let mouth = y > 3 && square > 30 && square < 60;
        square < 110 && !eyes && !mouth
    })
}

fn stripes() -> Vec<u8> {
    draw(|x, y| (x + y).rem_euclid(8) < 4)
}

fn random_key() -> Vec<u8> {
    let mut number: u64 = 7;
    let mut next = || {
        number = (number * 1103515245 + 12345) & 0x7FFF_FFFF;
        (number >> 16 & 1) as u8
    };
    (0..SIZE * SIZE).map(|_| next()).collect()
}

fn show(caption: &str, bits: &[u8]) {
    let cell = |&bit: &u8| if bit == 1 { 'o' } else { '.' };
    let rows = bits.chunks(SIZE as usize);
    let rows: Vec<String> = rows.map(|row| row.iter().map(cell).collect()).collect();
    show_picture(caption, &rows);
}

fn test_the_example() {
    let result = encrypt(&[1, 1, 0, 0], &[1, 0, 1, 0]);
    check_equal(
        "encrypt(&[1, 1, 0, 0], &[1, 0, 1, 0])",
        result,
        vec![0, 1, 1, 0],
    );
}

fn test_a_secret_picture() {
    let secret = encrypt(&face(), &random_key());
    show("Encrypted", &secret);
    let picture = encrypt(&secret, &random_key());
    show("Decrypted with the same key", &picture);
    check_equal("Is the decrypted picture right?", picture == face(), true);
}

fn test_the_same_key_twice() {
    let first = encrypt(&face(), &random_key());
    let second = encrypt(&stripes(), &random_key());
    show("The first secret picture", &first);
    show("The second secret picture", &second);
    let both = encrypt(&first, &second);
    show("Both together, without the key!", &both);
    check_equal(
        "Is the key gone?",
        both == encrypt(&face(), &stripes()),
        true,
    );
}

fn main() {
    run_tests![
        test_the_example,
        test_a_secret_picture,
        test_the_same_key_twice,
    ];
}
