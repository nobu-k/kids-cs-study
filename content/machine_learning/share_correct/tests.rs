fn test_learned_and_new_examples() {
    let learned = clouds(10, 60, 56);
    let new = clouds(99, 200, 56);
    let share = |name: &str, exam: &[Example], k: usize| {
        let answers: Vec<char> = exam
            .iter()
            .map(|one| vote(&learned, one.x, one.y, k))
            .collect();
        let labels: Vec<char> = exam.iter().map(|one| one.label).collect();
        let result = share_correct(&answers, &labels);
        println!(
            "      {name} examples, {k} neighbors: {:.0} % correct",
            100.0 * result
        );
        result
    };
    let what = "the share for learned examples and a single neighbor";
    check_close(what, share("learned", &learned, 1), 1.0);
    share("learned", &learned, 15);
    let result = share("new", &new, 1);
    share("new", &new, 15);
    check_equal("Is it worse for new examples?", result < 0.95, true);
}

fn test_three_of_four() {
    let result = share_correct(&['r', 'b', 'b', 'r'], &['r', 'b', 'r', 'r']);
    check_close("the share if one of four answers is wrong", result, 0.75);
}

fn test_all_or_nothing() {
    let result = share_correct(&['r', 'b'], &['r', 'b']);
    check_close("share_correct(&['r', 'b'], &['r', 'b'])", result, 1.0);
    let result = share_correct(&['r', 'b'], &['b', 'r']);
    check_close("share_correct(&['r', 'b'], &['b', 'r'])", result, 0.0);
}

fn main() {
    run_tests![
        test_learned_and_new_examples,
        test_three_of_four,
        test_all_or_nothing,
    ];
}
