fn test_three_programs() {
    let result = shortest_first(&[5, 1, 2]);
    check_equal("shortest_first(&[5, 1, 2])", result, vec![1, 2, 0]);
}

fn test_equal_durations() {
    let result = shortest_first(&[3, 2, 3, 2]);
    check_equal("shortest_first(&[3, 2, 3, 2])", result, vec![1, 3, 0, 2]);
}

fn test_the_programs_are_ready_sooner() {
    let durations = [9, 1, 7, 2, 4];
    let order = shortest_first(&durations);
    let ordered: Vec<usize> = order.iter().map(|&program| durations[program]).collect();
    let sum: usize = finish_times(&durations).iter().sum();
    check_equal("the sum of the times in the order of the queue", sum, 78);
    let sum: usize = finish_times(&ordered).iter().sum();
    check_equal("the sum of the times with the shortest first", sum, 48);
}

fn main() {
    run_tests![
        test_three_programs,
        test_equal_durations,
        test_the_programs_are_ready_sooner,
    ];
}
