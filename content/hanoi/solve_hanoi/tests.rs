fn test_one_disk() {
    let expected = vec![vec![vec![1], vec![], vec![]], vec![vec![], vec![], vec![1]]];
    check_equal("solve_hanoi(1)", solve_hanoi(1), expected);
}

fn test_two_disks() {
    let expected = vec![
        vec![vec![2, 1], vec![], vec![]],
        vec![vec![2], vec![1], vec![]],
        vec![vec![], vec![1], vec![2]],
        vec![vec![], vec![], vec![2, 1]],
    ];
    check_equal("solve_hanoi(2)", solve_hanoi(2), expected);
}

fn test_no_disks() {
    check_equal(
        "solve_hanoi(0)",
        solve_hanoi(0),
        vec![vec![vec![], vec![], vec![]]],
    );
}

fn test_four_disks() {
    let situations = solve_hanoi(4);
    for towers in &situations {
        let towers = towers.iter().map(|tower| {
            let disks: Vec<String> = tower.iter().map(|disk| disk.to_string()).collect();
            format!("{:.<7}", disks.join(" "))
        });
        println!("{}", towers.collect::<Vec<String>>().join("   "));
    }
    check_equal("the number of situations", situations.len(), 16);
    let all = vec![4, 3, 2, 1];
    let first = vec![all.clone(), vec![], vec![]];
    check_equal("the first situation", situations[0].clone(), first);
    let last = vec![vec![], vec![], all];
    check_equal("the last situation", situations[15].clone(), last);
}

fn test_all_towers_are_sorted() {
    for towers in solve_hanoi(8) {
        let mut ordered = towers.clone();
        for tower in &mut ordered {
            tower.sort();
            tower.reverse();
        }
        check_equal("the towers", towers, ordered);
    }
}

fn main() {
    run_tests![
        test_one_disk,
        test_two_disks,
        test_no_disks,
        test_four_disks,
        test_all_towers_are_sorted,
    ];
}
