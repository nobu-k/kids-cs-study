//: include ../shared/check_close.rs

//: include ../shared/random_numbers.rs

const SIZE: usize = 48;

/// Two clouds of examples that overlap a little.
fn clouds(seed: u64, count: usize, size: usize) -> Vec<Example> {
    let mut result = Vec::new();
    for (i, (label, cx, cy)) in [('r', 16.0, 18.0), ('b', 32.0, 30.0)]
        .into_iter()
        .enumerate()
    {
        let half = size as f64 / 2.0;
        let place = |center: f64, a: usize, b: usize| {
            (center + (a + b) as f64 / 2.0 - half).clamp(0.0, SIZE as f64 - 1.0)
        };
        for numbers in random_numbers(4 * count, size, seed + i as u64).chunks(4) {
            result.push(Example {
                x: place(cx, numbers[0], numbers[1]),
                y: place(cy, numbers[2], numbers[3]),
                label,
            });
        }
    }
    result
}

/// Shows the answer for each cell, and the examples.
fn show_map(caption: &str, examples: &[Example], answer: impl Fn(f64, f64) -> char) {
    let mut rows = vec![vec!['.'; SIZE]; SIZE];
    for (y, row) in rows.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            *cell = if answer(x as f64, y as f64) == 'r' {
                'o'
            } else {
                'c'
            };
        }
    }
    for example in examples {
        rows[example.y as usize][example.x as usize] = example.label;
    }
    let rows: Vec<String> = rows.into_iter().map(String::from_iter).collect();
    show_picture(caption, &rows);
}
