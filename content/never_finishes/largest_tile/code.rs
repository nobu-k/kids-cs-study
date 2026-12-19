/// Returns the side of the largest square tile that covers a floor without cutting.
fn largest_tile(mut width: u64, mut height: u64) -> u64 {
    //: bug
    let mut side = width.min(height);
    while width % side != 0 || height % side != 0 {
        side -= 1;
    }
    side
    //: begin
    while height != 0 {
        (width, height) = (height, width % height);
    }
    width
    //: end
}
