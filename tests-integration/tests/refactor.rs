fn let_signatures(path: &std::path::Path) -> datatest_stable::Result<()> {
    tests_integration::fixtures::refactor_let_signatures(path)
}

fn stylex_class_name(path: &std::path::Path) -> datatest_stable::Result<()> {
    tests_integration::fixtures::refactor_stylex_class_name(path)
}

datatest_stable::harness! {
    { test = let_signatures, root = "fixtures/refactor/let_signatures", pattern = r".*/Main\.purs$" },
    { test = stylex_class_name, root = "fixtures/refactor/stylex_class_name", pattern = r".*/Main\.purs$" },
}
