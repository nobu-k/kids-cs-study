fn test_keep_the_old_value() {
    let result = next_bits(&[1, 0, 1], &[0, 1, 1], 0);
    let what = "next_bits(&[1, 0, 1], &[0, 1, 1], 0)";
    check_equal(what, result, vec![1, 0, 1]);
}

fn test_store_the_new_value() {
    let result = next_bits(&[1, 0, 1], &[0, 1, 1], 1);
    let what = "next_bits(&[1, 0, 1], &[0, 1, 1], 1)";
    check_equal(what, result, vec![0, 1, 1]);
}

fn test_a_counter() {
    // The register always gets its own value plus 1.
    let mut stored = to_bits(0, 4);
    for _ in 0..20 {
        let lamps = stored.iter().rev();
        let row: String = lamps.map(|&bit| if bit == 1 { '#' } else { '.' }).collect();
        let caption = format!("The register counts: {}", to_number(&stored));
        show_picture(&caption, &[row]);
        stored = next_bits(&stored, &add_numbers(&stored, &to_bits(1, 4)), 1);
    }
    check_equal("the register after 20 rounds", stored, to_bits(4, 4));
}

fn main() {
    run_tests![
        test_keep_the_old_value,
        test_store_the_new_value,
        test_a_counter,
    ];
}
