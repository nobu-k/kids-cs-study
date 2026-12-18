impl<V> HashMap<V> {
    /// Turns `key` into a number.
    fn hash(key: &str) -> u64 {
        //: begin
        let mut result: u64 = 0;
        for byte in key.bytes() {
            result = result.wrapping_mul(31).wrapping_add(u64::from(byte));
        }
        result
        //: end
    }
}
