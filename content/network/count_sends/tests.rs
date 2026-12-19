#[track_caller]
fn check(arrives: &[bool], expected: usize) {
    let mut used = 0;
    let wire = || {
        used += 1;
        *arrives.get(used - 1).expect("the wire was used too often")
    };
    let what = format!("count_sends(wire), and what arrives is {arrives:?}");
    check_equal(&what, count_sends(wire), expected);
    check_equal("how often the wire was used", used, arrives.len());
}

fn test_everything_arrives() {
    check(&[true, true], 1);
}

fn test_the_packet_is_lost() {
    check(&[false, true, true], 2);
    check(&[false, false, false, true, true], 4);
}

fn test_the_confirmation_is_lost() {
    check(&[true, false, true, true], 2);
}

fn test_bad_luck() {
    check(&[false, true, false, false, true, false, true, true], 5);
}

fn main() {
    run_tests![
        test_everything_arrives,
        test_the_packet_is_lost,
        test_the_confirmation_is_lost,
        test_bad_luck,
    ];
}
