/// Returns the text with quotation marks, safe to use in SQL.
fn quote(text: &str) -> String {
    //: begin
    format!("'{}'", text.replace('\'', "''"))
    //: end
}
