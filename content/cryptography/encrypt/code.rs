/// Encrypts or decrypts the bits of a message.
fn encrypt(message: &[u8], key: &[u8]) -> Vec<u8> {
    //: begin
    message
        .iter()
        .zip(key)
        .map(|(bit, other)| bit ^ other)
        .collect()
    //: end
}
