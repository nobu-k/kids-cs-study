fn test_the_example() {
    check_equal("private_key(61, 53)", private_key(61, 53), 2753);
}

fn test_other_primes() {
    check_equal("private_key(11, 13)", private_key(11, 13), 113);
    check_equal("private_key(101, 113)", private_key(101, 113), 3953);
}

fn test_encrypt_and_decrypt() {
    let (n, d) = (101 * 113, private_key(101, 113));
    for letter in "secret".bytes() {
        let encrypted = power_mod(letter as u64, E, n);
        let decrypted = power_mod(encrypted, d, n) as u8 as char;
        let letter = letter as char;
        let what = format!("{letter:?}, encrypted to {encrypted} and decrypted again");
        check_equal(&what, decrypted, letter);
    }
}

fn main() {
    run_tests![
        test_the_example,
        test_other_primes,
        test_encrypt_and_decrypt
    ];
}
