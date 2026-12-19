fn test_two_senders() {
    let (mut first, mut second) = (1, 1);
    let mut rows = vec![vec!['.'; 120]; 41];
    for time in 0..120 {
        let lost = first + if time >= 40 { second } else { 0 } > 40;
        rows[40 - first.min(40)][time] = 'b';
        if time >= 40 {
            rows[40 - second.min(40)][time] = 'o';
            second = next_speed(second, lost);
        }
        first = next_speed(first, lost);
    }
    let rows: Vec<String> = rows.into_iter().map(String::from_iter).collect();
    show_picture(
        "The speed of two senders. Time goes from the left to the right.",
        &rows,
    );
    let fair = first.abs_diff(second) <= 2;
    check_equal("Do both have a fair share at the end?", fair, true);
}

fn test_everything_arrives() {
    check_equal("next_speed(7, false)", next_speed(7, false), 8);
}

fn test_a_packet_was_lost() {
    check_equal("next_speed(20, true)", next_speed(20, true), 10);
    check_equal("next_speed(5, true)", next_speed(5, true), 2);
    check_equal("next_speed(1, true)", next_speed(1, true), 1);
}

fn main() {
    run_tests![
        test_two_senders,
        test_everything_arrives,
        test_a_packet_was_lost,
    ];
}
