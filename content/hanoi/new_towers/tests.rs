fn test_three_disks() {
    check_equal(
        "new_towers(3)",
        new_towers(3),
        vec![vec![3, 2, 1], vec![], vec![]],
    );
}

fn test_one_disk() {
    check_equal(
        "new_towers(1)",
        new_towers(1),
        vec![vec![1], vec![], vec![]],
    );
}

fn test_no_disks() {
    check_equal("new_towers(0)", new_towers(0), vec![vec![], vec![], vec![]]);
}

fn main() {
    run_tests![test_three_disks, test_one_disk, test_no_disks,];
}
