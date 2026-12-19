fn insertion(numbers: &mut Vec<u64>) {
    insertion_sort(numbers);
}

fn merging(numbers: &mut Vec<u64>) {
    *numbers = merge_sort(numbers);
}

fn quick(numbers: &mut Vec<u64>) {
    quicksort(numbers);
}

fn counting(numbers: &mut Vec<u64>) {
    *numbers = counting_sort(numbers, COUNT);
}

const METHODS: [(&str, fn(&mut Vec<u64>)); 4] = [
    ("insertion sort", insertion),
    ("merge sort", merging),
    ("quicksort", quick),
    ("counting sort", counting),
];

fn test_the_competition() {
    let data = [
        ("mixed", many_numbers(COUNT, COUNT as u64)),
        ("sorted", (0..COUNT as u64).collect()),
        ("few different", many_numbers(COUNT, 4)),
    ];
    let names: Vec<String> = data.iter().map(|(name, _)| format!("{name:>14}")).collect();
    println!("{:22}{}", "", names.concat());
    for (name, method) in METHODS {
        let time = |(_, numbers): &(&str, Vec<u64>)| milliseconds(method, numbers);
        let times: Vec<String> = data
            .iter()
            .map(|one| format!("{:14.2}", time(one)))
            .collect();
        println!("      {name:16}{}", times.concat());
    }
}

/// Does nothing for 20 milliseconds.
fn wait(_: &mut Vec<u64>) {
    std::thread::sleep(std::time::Duration::from_millis(20));
}

fn test_a_method_that_takes_20_milliseconds() {
    let result = milliseconds(wait, &[]);
    println!("      measured: {result:.2} milliseconds");
    check_equal("Is the result at least 20?", result >= 20.0, true);
    check_equal("Is the result less than 1000?", result < 1000.0, true);
}

fn check_the_copy(numbers: &mut Vec<u64>) {
    check_equal(
        "the numbers that the method gets",
        numbers.clone(),
        vec![3, 1, 2],
    );
    numbers.sort();
}

fn test_the_method_gets_a_copy() {
    milliseconds(check_the_copy, &[3, 1, 2]);
}

fn main() {
    run_tests![
        test_the_competition,
        test_a_method_that_takes_20_milliseconds,
        test_the_method_gets_a_copy,
    ];
}
