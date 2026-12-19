fn champion() -> Rules {
    HashMap::from([
        (('A', '_'), ('1', 1, 'B')),
        (('A', '1'), ('1', -1, 'B')),
        (('B', '_'), ('1', -1, 'A')),
        (('B', '1'), ('_', -1, 'C')),
        (('C', '_'), ('1', 1, 'e')),
        (('C', '1'), ('1', -1, 'D')),
        (('D', '_'), ('1', 1, 'D')),
        (('D', '1'), ('_', 1, 'A')),
    ])
}

fn test_the_champion() {
    let rows = history(&champion(), 14);
    let picture: Vec<String> = rows.iter().map(|row| row.replace('1', "o")).collect();
    show_picture(
        "The tape of the busy beaver, from the first step to the last one",
        &picture,
    );
    check_equal("the number of steps", rows.len(), 107);
    let ones = rows.last().unwrap().matches('1').count();
    check_equal("the ones at the end", ones, 13);
}

fn test_two_steps() {
    let rules = HashMap::from([(('A', '_'), ('1', 1, 'B')), (('B', '_'), ('1', 1, 'C'))]);
    let expected = vec!["__1__".to_owned(), "__11_".to_owned()];
    check_equal(
        "history of a machine with two rules",
        history(&rules, 2),
        expected,
    );
}

fn main() {
    run_tests![test_the_champion, test_two_steps];
}
