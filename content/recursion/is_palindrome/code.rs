/// Returns whether the letters read the same in both directions.
fn is_palindrome(letters: &[char]) -> bool {
    //: begin
    if letters.len() < 2 {
        return true;
    }
    let last = letters.len() - 1;
    letters[0] == letters[last] && is_palindrome(&letters[1..last])
    //: end
}
