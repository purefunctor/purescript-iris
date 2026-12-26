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

#[test]
fn unfinished_nested_arrays() {
    let depth = 10_000;
    let source = format!("module Deep where\n\nx = {}1\n", "[".repeat(depth));
    let lexed = lexing::lex(&source);
    let tokens = lexing::layout(&lexed);
    let (parsed, errors) = parsing::parse(&lexed, &tokens);
    assert_eq!(parsed.syntax_node().text(&source), source);
    assert_eq!(errors.iter().filter(|e| &*e.message == "Expected ']'").count(), depth);
}

#[test]
fn nested_expression_operands() {
    use syntax::SyntaxKind::{ExpressionCaseOf, ExpressionInfixChain, ExpressionOperatorChain};

    let depth = 1024;
    let open = "{a: [1, (1 + b `f` case a of b -> if ".repeat(depth);
    let close = " then b else c)]}".repeat(depth);
    let source = format!("module Deep where\n\nx = {open}a{close}\n");
    let lexed = lexing::lex(&source);
    let tokens = lexing::layout(&lexed);
    let (parsed, errors) = parsing::parse(&lexed, &tokens);
    assert!(errors.is_empty(), "{:?}", errors.first());
    let root = parsed.syntax_node();
    assert_eq!(root.text(&source), source);
    let kinds = [ExpressionOperatorChain, ExpressionInfixChain, ExpressionCaseOf];
    let nodes =
        root.preorder_pointers().map(|node| node.kind()).filter(|kind| kinds.contains(kind));
    assert!(nodes.eq(std::iter::repeat_n(kinds, depth).flatten()));
}

#[test]
fn nested_guarded_bindings() {
    let open = "let a | b = c where c = ".repeat(1024);
    let close = " in a".repeat(1024);
    let source = format!("module Deep where\n\nx = {open}b{close}\n");
    let lexed = lexing::lex(&source);
    let tokens = lexing::layout(&lexed);
    let (parsed, errors) = parsing::parse(&lexed, &tokens);
    assert!(errors.is_empty(), "{:?}", errors.first());
    assert_eq!(parsed.syntax_node().text(&source), source);
}

#[test]
fn nested_binders() {
    let open = "(Just z@[{a: ".repeat(2048);
    let close = ", y}])".repeat(2048);
    let source = format!("module Deep where\n\nx {open}a{close} = a\n");
    let lexed = lexing::lex(&source);
    let tokens = lexing::layout(&lexed);
    let (parsed, errors) = parsing::parse(&lexed, &tokens);
    assert!(errors.is_empty(), "{:?}", errors.first());
    assert_eq!(parsed.syntax_node().text(&source), source);
}

#[test]
fn nested_type_arguments() {
    let open = "F (forall (a :: { b :: (c :: ".repeat(1024);
    let close = " | r) }). a)".repeat(1024);
    let source = format!("module Deep where\n\nx :: {open}Type{close}\n");
    let lexed = lexing::lex(&source);
    let tokens = lexing::layout(&lexed);
    let (parsed, errors) = parsing::parse(&lexed, &tokens);
    assert!(errors.is_empty(), "{:?}", errors.first());
    assert_eq!(parsed.syntax_node().text(&source), source);
}

#[test]
fn nested_type_chains() {
    use syntax::SyntaxKind::{TypeArrow, TypeConstrained, TypeForall, TypeKinded};

    let depth = 4096;
    let chain = "forall a. C a => a -> B :: ".repeat(depth);
    let source = format!("module Deep where\n\nx :: {chain}Type\n");
    let lexed = lexing::lex(&source);
    let tokens = lexing::layout(&lexed);
    let (parsed, errors) = parsing::parse(&lexed, &tokens);
    assert!(errors.is_empty(), "{:?}", errors.first());
    let root = parsed.syntax_node();
    assert_eq!(root.text(&source), source);
    let kinds = [TypeKinded, TypeForall, TypeConstrained, TypeArrow];
    let nodes =
        root.preorder_pointers().map(|node| node.kind()).filter(|kind| kinds.contains(kind));
    assert!(nodes.eq(std::iter::repeat_n(kinds, depth).flatten()));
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
