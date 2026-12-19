/// Returns the code of each letter in the tree.
fn letter_codes(tree: &Tree) -> HashMap<char, String> {
    let mut codes = HashMap::new();
    add_codes(tree, "", &mut codes);
    codes
}

/// Adds the codes of the letters in `tree` to `codes`. `way` leads to this tree.
fn add_codes(tree: &Tree, way: &str, codes: &mut HashMap<char, String>) {
    //: begin
    match tree {
        Tree::Leaf(letter) => {
            codes.insert(*letter, way.to_owned());
        }
        Tree::Branch(left, right) => {
            add_codes(left, &format!("{way}0"), codes);
            add_codes(right, &format!("{way}1"), codes);
        }
    }
    //: end
}
