/// Executes one of the two blocks.
fn run_if(condition: &Expression, then: &Block, otherwise: &Block, state: &mut State) {
    //: begin
    if evaluate(condition, state) != 0 {
        run_block(then, state);
    } else {
        run_block(otherwise, state);
    }
    //: end
}
