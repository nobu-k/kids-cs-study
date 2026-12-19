/// Returns the bits of the compressed text, and the tree to read them.
fn compress(text: &str) -> (String, Tree) {
    //: begin
    let tree = build_tree(&count_letters(text));
    let codes = letter_codes(&tree);
    (encode(text, &codes), tree)
    //: end
}
