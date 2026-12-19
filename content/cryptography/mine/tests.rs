#[track_caller]
fn check(difficulty: u64) {
    let number = mine(0, "Ana pays Ben 5", difficulty);
    println!(
        "      difficulty {difficulty}: found after {} attempts",
        number + 1
    );
    let rest = |number: u64| link(0, &format!("Ana pays Ben 5 {number}")) % difficulty;
    let what = format!("the remainder for the number {number} and the difficulty {difficulty}");
    check_equal(&what, rest(number), 0);
    let smaller = (0..number).any(|other| rest(other) == 0);
    check_equal("Is there a smaller number?", smaller, false);
}

fn test_easy() {
    check(1);
    check(10);
}

fn test_harder() {
    check(100);
    check(1000);
}

fn test_the_block_before_matters() {
    let one = mine(1, "Ana pays Ben 5", 1000);
    let other = mine(2, "Ana pays Ben 5", 1000);
    let what = "Are the numbers after two different blocks different?";
    check_equal(what, one != other, true);
}

fn main() {
    run_tests![test_easy, test_harder, test_the_block_before_matters];
}
