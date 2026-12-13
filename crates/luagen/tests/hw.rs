use luagen::{ast::*, printer::format_chunk};

#[test]
fn hw() {
    let msg = "Hello, World!";
    let code = format_chunk(
        &Chunk {
            block: Block {
                stats: vec![Stat::Function {
                    name: FuncName {
                        base: "main".to_string(),
                        fields: Vec::new(),
                        method: None,
                    },
                    body: FuncBody {
                        params: ParList {
                            names: Vec::new(),
                            vararg: None,
                        },
                        body: Block {
                            stats: vec![Stat::Call(FunctionCall {
                                callee: Box::new(PrefixExp::Var(Var::Name("print".to_string()))),
                                method: None,
                                args: Args::String(msg.as_bytes().to_vec()),
                            })],
                            ret: None,
                        },
                    },
                }],
                ret: None,
            },
        },
        "    ",
    );
    println!("{}", code);
}
