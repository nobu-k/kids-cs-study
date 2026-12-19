fn test_four_corners() {
    let size = 48;
    let mut canvas = new_canvas(size, size);
    let last = (size - 1) as f64;
    for y in 0..size {
        for x in 0..size {
            let above = mix(0.0, 9.0, x as f64 / last);
            let below = mix(9.0, 4.0, x as f64 / last);
            let shade = mix(above, below, y as f64 / last).round().clamp(0.0, 9.0);
            canvas[y][x] = (b'0' + shade as u8) as char;
        }
    }
    show_picture("Only the four corners are given", &rows_of(&canvas));
    let end = size - 1;
    let corners = [
        canvas[0][0],
        canvas[0][end],
        canvas[end][0],
        canvas[end][end],
    ];
    check_equal("the corners", corners, ['0', '9', '9', '4']);
}

fn test_the_ends() {
    check_close("mix(10.0, 20.0, 0.0)", mix(10.0, 20.0, 0.0), 10.0);
    check_close("mix(10.0, 20.0, 1.0)", mix(10.0, 20.0, 1.0), 20.0);
}

fn test_between() {
    check_close("mix(10.0, 20.0, 0.3)", mix(10.0, 20.0, 0.3), 13.0);
    check_close("mix(100.0, 500.0, 0.25)", mix(100.0, 500.0, 0.25), 200.0);
}

fn test_backwards() {
    check_close("mix(9.0, 4.0, 0.2)", mix(9.0, 4.0, 0.2), 8.0);
}

fn main() {
    run_tests![
        test_four_corners,
        test_the_ends,
        test_between,
        test_backwards
    ];
}
