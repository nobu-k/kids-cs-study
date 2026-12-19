/// Returns the content of the disk that protects the others.
fn parity(disks: &[Vec<u8>]) -> Vec<u8> {
    let mut result = vec![0; disks[0].len()];
    //: bug
    // TODO: write your code here
    //: begin
    for disk in disks {
        for (i, value) in disk.iter().enumerate() {
            result[i] ^= value;
        }
    }
    //: end
    result
}
