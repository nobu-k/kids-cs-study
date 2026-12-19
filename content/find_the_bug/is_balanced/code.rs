fn partner_of(sign: char) -> char {
    match sign {
        ')' => '(',
        ']' => '[',
        _ => '{',
    }
}

/// Returns whether each bracket in `text` has a partner in the right order.
fn is_balanced(text: &str) -> bool {
    //: bug
    let mut stack = Vec::new();
    for sign in text.chars() {
        if "([{".contains(sign) {
            stack.push(sign);
        } else if ")]}".contains(sign) && stack.pop() != Some(partner_of(sign)) {
            return false;
        }
    }
    true
    //: begin
    let mut stack = Vec::new();
    for sign in text.chars() {
        if "([{".contains(sign) {
            stack.push(sign);
        } else if ")]}".contains(sign) && stack.pop() != Some(partner_of(sign)) {
            return false;
        }
    }
    stack.is_empty()
    //: end
}
