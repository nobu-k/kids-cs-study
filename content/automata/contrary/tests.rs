#[track_caller]
fn refutes(name: &str, halts: fn(&Contrary) -> bool) {
    let program = Contrary { halts };
    let claim = if halts(&program) {
        "stops"
    } else {
        "runs forever"
    };
    let truth = program.run();
    let what = format!("{name} claims that the program {claim}. Is that wrong?");
    let wrong = ["stops", "runs forever"].contains(&truth) && truth != claim;
    check_equal(&what, wrong, true);
}

fn test_an_optimist() {
    refutes("an optimist", |_| true);
}

fn test_a_pessimist() {
    refutes("a pessimist", |_| false);
}

fn test_somebody_who_looks_at_the_program() {
    refutes("somebody who looks at the size", |program| {
        size_of_val(program) > 4
    });
}

fn test_the_exact_answers() {
    let optimist = Contrary { halts: |_| true };
    check_equal(
        "the contrary of an optimist",
        optimist.run(),
        "runs forever",
    );
    let pessimist = Contrary { halts: |_| false };
    check_equal("the contrary of a pessimist", pessimist.run(), "stops");
}

fn main() {
    run_tests![
        test_an_optimist,
        test_a_pessimist,
        test_somebody_who_looks_at_the_program,
        test_the_exact_answers,
    ];
}
