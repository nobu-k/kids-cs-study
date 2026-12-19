use std::time::{SystemTime, UNIX_EPOCH};

const WIDTH: usize = 20;
const HEIGHT: usize = 10;

/// Brings the walls into a random order. `seed` decides in which one.
fn shuffle(walls: &mut [(usize, usize)], mut seed: u64) {
    for last in (1..walls.len()).rev() {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        walls.swap(last, (seed >> 33) as usize % (last + 1));
    }
}

fn main() {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let mut walls = all_walls(WIDTH, HEIGHT);
    shuffle(&mut walls, now.as_nanos() as u64);
    let opened = open_walls(WIDTH * HEIGHT, &walls);
    for line in draw_maze(WIDTH, HEIGHT, &opened) {
        println!("{line}");
    }
}
