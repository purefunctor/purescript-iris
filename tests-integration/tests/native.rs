fn native(path: &std::path::Path) -> datatest_stable::Result<()> {
    tests_integration::fixtures::native(path)
}

datatest_stable::harness! {
    { test = native, root = "fixtures/native", pattern = r".*/Main\.purs$" },
}
