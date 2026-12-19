/// Executes the body as long as the condition is true.
fn run_while(condition: &Expression, body: &Block, state: &mut State) {
    //: begin
    while evaluate(condition, state) != 0 {
        run_block(body, state);
    }
    //: end
}
