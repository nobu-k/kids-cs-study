fn test_pictures() {
    for rule in [30, 90, 110] {
        let size = 79;
        let start = if rule == 110 { size - 2 } else { size / 2 };
        let mut rows = vec![vec![0; size]];
        rows[0][start] = 1;
        for _ in 0..38 {
            rows.push(next_row(rule, rows.last().unwrap()));
        }
        show_picture(&format!("Rule {rule}"), &picture_of(&rows));
    }
    let what = "the cells in the last row of rule 90";
    check_equal(what, next_row(90, &[0, 1, 0]), vec![1, 0, 1]);
}

fn test_rule_30() {
    let row = next_row(30, &[0, 0, 1, 0, 0]);
    check_equal("next_row(30, &[0, 0, 1, 0, 0])", row, vec![0, 1, 1, 1, 0]);
    let row = next_row(30, &[0, 1, 1, 1, 0]);
    check_equal("next_row(30, &[0, 1, 1, 1, 0])", row, vec![1, 1, 0, 0, 1]);
}

fn test_the_row_is_a_ring() {
    let row = next_row(90, &[1, 0, 0, 0, 0]);
    check_equal("next_row(90, &[1, 0, 0, 0, 0])", row, vec![0, 1, 0, 0, 1]);
}

fn main() {
    run_tests![test_pictures, test_rule_30, test_the_row_is_a_ring];
}
