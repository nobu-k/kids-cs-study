/// Returns the nine bits of a mode as a text such as rwxr-x---.
fn mode_text(mode: u32) -> String {
    //: begin
    let letters = "rwxrwxrwx".chars().enumerate();
    letters
        .map(|(i, letter)| {
            if mode >> (8 - i) & 1 == 1 {
                letter
            } else {
                '-'
            }
        })
        .collect()
    //: end
}
