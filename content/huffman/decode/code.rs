/// Returns the text that was encoded as `bits` with the codes of `tree`.
fn decode(bits: &str, tree: &Tree) -> String {
    //: begin
    let mut text = String::new();
    let mut node = tree;
    for bit in bits.chars() {
        if let Tree::Branch(left, right) = node {
            node = if bit == '0' { left } else { right };
        }
        if let Tree::Leaf(letter) = node {
            text.push(*letter);
            node = tree;
        }
    }
    text
    //: end
}
