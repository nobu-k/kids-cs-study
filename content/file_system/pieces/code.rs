/// Returns the parts of the blocks that contain these bytes of a file.
fn pieces(position: usize, length: usize, size: usize) -> Vec<(usize, usize, usize)> {
    let (mut position, mut length) = (position, length);
    let mut parts = Vec::new();
    while length > 0 {
        //: bug
        // TODO: write your code here
        position += length;
        length = 0;
        //: begin
        let start = position % size;
        let part = length.min(size - start);
        parts.push((position / size, start, part));
        position += part;
        length -= part;
        //: end
    }
    parts
}
