use std::time::Instant;

const COUNT: u64 = 20000;

fn insertion(numbers: &[u64]) {
    insertion_sort(&mut numbers.to_vec());
}

fn merging(numbers: &[u64]) {
    std::hint::black_box(merge_sort(numbers));
}

fn quick(numbers: &[u64]) {
    quicksort(&mut numbers.to_vec());
}

fn counting(numbers: &[u64]) {
    std::hint::black_box(counting_sort(numbers, COUNT as usize));
}

const METHODS: [(&str, fn(&[u64])); 4] = [
    ("insertion sort", insertion),
    ("merge sort", merging),
    ("quicksort", quick),
    ("counting sort", counting),
];

/// Returns numbers below `limit` in a mixed order.
fn mixed(limit: u64) -> Vec<u64> {
    let mut state: u64 = 1;
    let mut next = || {
        state = (state * 1103515245 + 12345) % (1 << 31);
        state / 65536 % limit
    };
    (0..COUNT).map(|_| next()).collect()
}

fn main() {
    let data = [
        ("mixed", mixed(COUNT)),
        ("sorted", (0..COUNT).collect()),
        ("few different", mixed(4)),
    ];
    print!("{:16}", "");
    for (name, _) in &data {
        print!("{name:>14}");
    }
    println!();
    for (name, method) in METHODS {
        print!("{name:16}");
        for (_, numbers) in &data {
            let start = Instant::now();
            method(numbers);
            print!("{:14.2}", start.elapsed().as_secs_f64() * 1000.0);
        }
        println!();
    }
}
