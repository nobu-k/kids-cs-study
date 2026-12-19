#[track_caller]
fn check(tickets: &[u32], number: u32, expected: usize) {
    let what = format!("draw(&{tickets:?}, {number:?})");
    check_equal(&what, draw(tickets, number), expected);
}

fn test_the_example() {
    check(&[5, 2, 3], 6, 1);
}

fn test_first_and_last_ticket() {
    check(&[5, 2, 3], 0, 0);
    check(&[5, 2, 3], 9, 2);
}

fn test_at_the_borders() {
    check(&[5, 2, 3], 4, 0);
    check(&[5, 2, 3], 5, 1);
    check(&[5, 2, 3], 7, 2);
}

fn test_a_task_without_tickets() {
    check(&[2, 0, 2], 2, 2);
}

fn main() {
    run_tests![
        test_the_example,
        test_first_and_last_ticket,
        test_at_the_borders,
        test_a_task_without_tickets,
    ];
}
