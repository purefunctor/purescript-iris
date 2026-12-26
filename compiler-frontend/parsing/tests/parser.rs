use test_each_file::test_each_file;

#[test]
fn nested_expression_prefixes() {
    let open = "f ([\\a -> if a then 1 else let b = 2 in ".repeat(1500);
    let close = ", 3]) x".repeat(1500);
    let source = format!("module Deep where\n\nx = {open}b{close}\n");
    let lexed = lexing::lex(&source);
    let tokens = lexing::layout(&lexed);
    let (parsed, errors) = parsing::parse(&lexed, &tokens);
    assert!(errors.is_empty(), "{:?}", errors.first());
    assert_eq!(parsed.syntax_node().text(&source), source);
}

test_each_file! { in "./compiler-frontend/parsing/tests/parser" => |content: &str| {
    let content = content.replace("\r\n", "\n").replace("\r", "\n");
    let lexed = lexing::lex(&content);

    for index in 0..lexed.len() - 1 {
        let partial = lexed.text_in_range(0..index + 1);
        let lexed = lexing::lex(partial);
        let tokens = lexing::layout(&lexed);
        let (parsed, _) = parsing::parse(&lexed, &tokens);
        let node = parsed.syntax_node();
        assert_eq!(node.text(partial), partial);
    }

    let tokens = lexing::layout(&lexed);
    let (parsed, errors) = parsing::parse(&lexed, &tokens);
    let node = parsed.syntax_node();
    assert_eq!(node.text(&content), content);
    insta::with_settings!({ omit_expression => true }, {
        insta::assert_debug_snapshot!((node.debug(&content), errors));
    });
}}
