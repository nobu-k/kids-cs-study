/// Returns the bits of the sum of two numbers with the same number of bits.
fn add_numbers(a: &[Bit], b: &[Bit]) -> Vec<Bit> {
    //: begin
    let mut result = Vec::new();
    let mut carry = 0;
    for (&bit_a, &bit_b) in a.iter().zip(b) {
        let (digit, next) = add_three(bit_a, bit_b, carry);
        result.push(digit);
        carry = next;
    }
    result
    //: end
}
