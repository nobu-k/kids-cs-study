/// Creates three blocks that are in order.
fn chain() -> Vec<(&'static str, u64)> {
    let mut before = 0;
    let texts = ["Ana pays Ben 5", "Ben pays Cem 2", "Cem pays Ana 1"];
    let block = |text| {
        before = link(before, text);
        (text, before)
    };
    texts.into_iter().map(block).collect()
}

fn test_a_chain_in_order() {
    check_equal(
        "first_wrong_block(&chain)",
        first_wrong_block(&chain()),
        None,
    );
    check_equal("first_wrong_block(&[])", first_wrong_block(&[]), None);
}

fn test_a_changed_text() {
    let mut blocks = chain();
    blocks[1].0 = "Ben pays Cem 200";
    let what = "after changing the text in block 1";
    check_equal(what, first_wrong_block(&blocks), Some(1));
}

fn test_a_repaired_fingerprint() {
    let mut blocks = chain();
    let text = "Ana pays Ben 500";
    blocks[0] = (text, link(0, text));
    let what = "after changing block 0 and its fingerprint";
    check_equal(what, first_wrong_block(&blocks), Some(1));
}

fn main() {
    run_tests![
        test_a_chain_in_order,
        test_a_changed_text,
        test_a_repaired_fingerprint,
    ];
}
