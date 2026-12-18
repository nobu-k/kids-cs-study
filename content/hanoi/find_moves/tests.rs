type Moves = Vec<(usize, usize)>;

#[track_caller]
fn check(count: u32, [source, target, spare]: [usize; 3], expected: Moves) {
    let what = format!("find_moves({count}, {source}, {target}, {spare})");
    check_equal(&what, find_moves(count, source, target, spare), expected);
}

fn test_no_disks() {
    check(0, [0, 2, 1], vec![]);
}

fn test_one_disk() {
    check(1, [0, 2, 1], vec![(0, 2)]);
    check(1, [1, 0, 2], vec![(1, 0)]);
}

fn test_two_disks() {
    check(2, [0, 2, 1], vec![(0, 1), (0, 2), (1, 2)]);
    check(2, [2, 1, 0], vec![(2, 0), (2, 1), (0, 1)]);
}

fn test_three_disks() {
    let expected = vec![(0, 2), (0, 1), (2, 1), (0, 2), (1, 0), (1, 2), (0, 2)];
    check(3, [0, 2, 1], expected);
}

fn test_ten_disks() {
    let moves = find_moves(10, 0, 2, 1);
    check_equal("the number of moves for 10 disks", moves.len(), 1023);
    let all: Vec<u32> = (1..=10).rev().collect();
    let mut towers = [all.clone(), vec![], vec![]];
    for (source, target) in moves {
        let disk = towers[source].pop().expect("a move from an empty peg");
        if let Some(&below) = towers[target].last()
            && below < disk
        {
            panic!("the disk {disk} was put on the disk {below}");
        }
        towers[target].push(disk);
    }
    check_equal("the towers at the end", towers, [vec![], vec![], all]);
}

fn main() {
    run_tests![
        test_no_disks,
        test_one_disk,
        test_two_disks,
        test_three_disks,
        test_ten_disks,
    ];
}
