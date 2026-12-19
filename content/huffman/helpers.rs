/// Returns a tree as text, e.g. (a (b c)) for a on the left, and b and c on the right.
fn describe(tree: &Tree) -> String {
    match tree {
        Tree::Leaf(letter) => letter.to_string(),
        Tree::Branch(left, right) => format!("({} {})", describe(left), describe(right)),
    }
}

fn leaf(letter: char) -> Box<Tree> {
    Box::new(Tree::Leaf(letter))
}

fn branch(left: Box<Tree>, right: Box<Tree>) -> Box<Tree> {
    Box::new(Tree::Branch(left, right))
}

/// Creates the tree from the description of letter_codes: (a ((c d) (b r))).
fn sample_tree() -> Tree {
    let right = branch(branch(leaf('c'), leaf('d')), branch(leaf('b'), leaf('r')));
    *branch(leaf('a'), right)
}

fn sample_codes() -> HashMap<char, String> {
    [
        ('a', "0"),
        ('c', "100"),
        ('d', "101"),
        ('b', "110"),
        ('r', "111"),
    ]
    .map(|(letter, code)| (letter, code.to_owned()))
    .into()
}
