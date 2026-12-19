#[track_caller]
fn check(secret: &str, expected: u8) {
    check_equal(
        &format!("guess_shift({secret:?})"),
        guess_shift(secret),
        expected,
    );
}

fn test_the_example() {
    check("wkh wuhh qhduhvw wkh eulgjh", 3);
}

fn test_every_shift() {
    let text = "we meet at the old bridge when the sun sets, then we leave together";
    for shift in 0..26 {
        check(&shift_text(text, shift), shift);
    }
}

fn test_read_the_message() {
    let secret = "aopz tlzzhnl pz zljyla, huk uvivkf zovbsk ilhisl av ylhk pa";
    let plain = shift_text(secret, 26 - guess_shift(secret));
    let expected = "this message is secret, and nobody should beable to read it";
    check_equal("the decrypted message", plain.as_str(), expected);
}

fn main() {
    run_tests![test_the_example, test_every_shift, test_read_the_message];
}
