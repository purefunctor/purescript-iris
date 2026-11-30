fn docs(path: &std::path::Path) -> datatest_stable::Result<()> {
    tests_integration::fixtures::docs(path)
}

fn edited_documentation(path: &std::path::Path) -> datatest_stable::Result<()> {
    let loaded = tests_integration::load_fixture(path.parent().unwrap())?;
    let engine = &loaded.engine;
    let file = engine.module_file("Main").unwrap();
    let source = loaded.files.content(file);
    let unannotated = source.replace("-- |", "--  ");
    let indexed = engine.indexed(file)?;
    let item = indexed.names.types.lookup("Box").unwrap();
    for (source, expected) in [
        (unannotated.as_str(), ""),
        (&source, "Box data type."),
        (&source.replace("Box data type.", "New data type."), "New data type."),
        (unannotated.as_str(), ""),
    ] {
        engine.set_content(file, source);
        assert_eq!(engine.documented(file)?.types.get(&item), Some(expected));
    }
    Ok(())
}

datatest_stable::harness! {
    { test = docs, root = "fixtures/docs", pattern = r".*/Main\.purs$" },
    { test = edited_documentation, root = "fixtures/docs/1783036860_instance_type_parents", pattern = r"Main\.purs$" },
}
