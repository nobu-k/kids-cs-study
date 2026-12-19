/// Returns the number for a list of bits, the last digit first.
fn to_number(bits: &[Bit]) -> u32 {
    //: begin
    let (mut number, mut value) = (0, 1);
    for &bit in bits {
        number += u32::from(bit) * value;
        value *= 2;
    }
    number
    //: end
}
