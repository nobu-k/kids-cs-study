fn test_some_codes() {
    check_equal("decode(307)", decode(307), ("store", 7));
    check_equal("decode(0)", decode(0), ("stop", 0));
    check_equal("decode(899)", decode(899), ("jump_if_zero", 99));
}

fn test_every_instruction() {
    for name in NAMES {
        for number in [0, 5, 42] {
            let code = encode(name, number);
            check_equal(&format!("decode({code})"), decode(code), (name, number));
        }
    }
}

fn test_a_program_from_numbers() {
    // The numbers are a program that adds memory[0] and memory[1].
    let mut c = computer_with(&[30, 12], 0, 0);
    let program: Vec<Instruction> = [200, 501, 400, 0].into_iter().map(decode).collect();
    c.run(&program, 1000);
    let what = "the output of the program 200, 501, 400, 0";
    check_equal(what, c.output, vec![42]);
}

fn main() {
    run_tests![
        test_some_codes,
        test_every_instruction,
        test_a_program_from_numbers,
    ];
}
