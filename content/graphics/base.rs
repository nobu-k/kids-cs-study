//: include ../shared/settings.rs

//: baseline new_canvas(width, height)
/// The rows of cells. A '.' is an empty cell. The letters r, g, b, y, o, p, c and m
/// are colors, and the digits 0 to 9 are shades of gray from black to white.
///
/// The cell in column x and row y is canvas[y][x]. The first row is at the top.
type Canvas = Vec<Vec<char>>;

fn new_canvas(width: usize, height: usize) -> Canvas {
    vec![vec!['.'; width]; height]
}

//: sections
