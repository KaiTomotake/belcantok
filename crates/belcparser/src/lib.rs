pub mod ast;

lalrpop_util::lalrpop_mod!(
    #[rustfmt::skip]
    pub grammar
);

#[test]
fn hw() {
    let source = "let tmp = 1 + 2;\nprint tmp;";
    let parser = grammar::ProgramParser::new();
    dbg!(parser.parse(source).unwrap());
}
