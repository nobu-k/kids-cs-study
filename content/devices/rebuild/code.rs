/// Returns the content of the only disk that is `None`.
fn rebuild(disks: &[Option<Vec<u8>>]) -> Vec<u8> {
    //: begin
    let combine = |a: Vec<u8>, b: Vec<u8>| a.iter().zip(&b).map(|(x, y)| x ^ y).collect();
    disks.iter().flatten().cloned().reduce(combine).unwrap()
    //: end
}
