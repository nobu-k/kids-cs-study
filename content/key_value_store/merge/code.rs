/// A row of a table. The value `None` is a tombstone.
type Row<'a> = (&'a str, Option<&'a str>);

/// Merges two sorted tables. If a key is in both, the newer pair wins.
fn merge<'a>(newer: &[Row<'a>], older: &[Row<'a>]) -> Vec<Row<'a>> {
    let mut merged = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < newer.len() && j < older.len() {
        //: bug
        // TODO: take the pair with the smaller key
        break;
        //: begin
        if newer[i].0 <= older[j].0 {
            if newer[i].0 == older[j].0 {
                j += 1;
            }
            merged.push(newer[i]);
            i += 1;
        } else {
            merged.push(older[j]);
            j += 1;
        }
        //: end
    }
    merged.extend(&newer[i..]);
    merged.extend(&older[j..]);
    merged
}
