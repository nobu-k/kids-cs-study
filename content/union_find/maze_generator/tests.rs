/// Returns a function that returns random numbers from 0 to limit - 1.
fn dice(mut seed: u64) -> impl FnMut(usize) -> usize {
    move |limit| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize % limit
    }
}

fn test_three_mazes() {
    let now = std::time::SystemTime::now();
    let now = now.duration_since(std::time::UNIX_EPOCH).unwrap();
    for (width, height) in [(10, 6), (20, 10), (30, 20)] {
        let mut walls = all_walls(width, height);
        shuffle(&mut walls, dice(now.as_nanos() as u64));
        let maze = draw_maze(width, height, &open_walls(width * height, &walls));
        show_picture(&format!("A maze with {width} x {height} cells"), &maze);
        check_equal("the number of lines", maze.len(), 2 * height + 1);
    }
}

fn test_nothing_is_lost() {
    let mut things: Vec<u64> = (0..100).collect();
    shuffle(&mut things, dice(1));
    let is_sorted = things.is_sorted();
    check_equal("Is the order still the same?", is_sorted, false);
    things.sort();
    check_equal("the elements, sorted again", things, (0..100).collect());
}

fn test_every_order_is_equally_likely() {
    let mut roll = dice(1);
    let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
    for _ in 0..30000 {
        let mut things = ['A', 'B', 'C'];
        shuffle(&mut things, &mut roll);
        *counts.entry(String::from_iter(things)).or_default() += 1;
    }
    println!("      {counts:?}");
    check_equal("the number of different orders", counts.len(), 6);
    let fair = counts.values().all(|count| (4700..5300).contains(count));
    check_equal("Does each order appear about 5000 times?", fair, true);
}

fn test_short_lists() {
    let mut things: [char; 0] = [];
    shuffle(&mut things, dice(1));
    let mut things = ['A'];
    shuffle(&mut things, dice(1));
    check_equal("['A'] after shuffle", things, ['A']);
}

fn main() {
    run_tests![
        test_three_mazes,
        test_nothing_is_lost,
        test_every_order_is_equally_likely,
        test_short_lists,
    ];
}
