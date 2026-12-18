/// Seven, two, nine, five and one, followed by three empty slots.
fn five_elements() -> Deque<i32> {
    let mut slots: Vec<Option<i32>> = [7, 2, 9, 5, 1].map(Some).to_vec();
    slots.resize(8, None);
    deque_with(&slots, 0, 5)
}

fn test_insert_near_the_front() {
    let mut d = five_elements();
    d.insert(1, 4);
    check_equal("the elements", elements(&d), vec![7, 4, 2, 9, 5, 1]);
    check_equal("the front, which moves,", d.front, 7);
    check_equal("slot 1, which stays as it is,", d.buffer[1], Some(2));
}

fn test_insert_near_the_back() {
    let mut d = five_elements();
    d.insert(4, 4);
    check_equal("the elements", elements(&d), vec![7, 2, 9, 5, 4, 1]);
    check_equal("the front, which does not move,", d.front, 0);
}

fn test_insert_at_both_ends() {
    let mut d = deque_of(&[7, 2, 9]);
    d.insert(0, 5);
    d.insert(4, 1);
    check_equal("the elements", elements(&d), vec![5, 7, 2, 9, 1]);
}

fn test_insert_into_an_empty_deque() {
    let mut d = Deque::new();
    d.insert(0, 7);
    check_equal("the elements", elements(&d), vec![7]);
}

fn test_insert_at_every_position() {
    for position in 0..9 {
        let mut d = deque_with(&[4, 5, 6, 7, 0, 1, 2, 3].map(Some), 4, 8);
        d.insert(position, 9);
        let mut expected: Vec<i32> = (0..8).collect();
        expected.insert(position, 9);
        let what = format!("the elements after d.insert({position}, 9)");
        check_equal(&what, elements(&d), expected);
    }
}

fn test_insert_after_the_end() {
    let mut d = deque_of(&[7, 2, 9]);
    check_panics("d.insert(4, 5)", || d.insert(4, 5));
}

fn main() {
    run_tests![
        test_insert_near_the_front,
        test_insert_near_the_back,
        test_insert_at_both_ends,
        test_insert_into_an_empty_deque,
        test_insert_at_every_position,
        test_insert_after_the_end,
    ];
}
