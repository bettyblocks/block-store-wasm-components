mod bindings {
    wasmtime_testing_helper::bindgen!("main");

    wasmtime_testing_helper::setup!(Main);
}

fn run(
    code: &str,
) -> Result<bindings::exports::betty_blocks::monty_python::monty_python::Output, String> {
    let harness = bindings::harness();
    let mut component = bindings::instantiate(harness);

    component
        .component
        .betty_blocks_monty_python_monty_python()
        .call_run(&mut component.store, code)
        .unwrap()
}

#[test]
fn it_returns_the_result_stdout_and_stderr() {
    let output =
        run("import sys\nprint('out')\nprint('err', file=sys.stderr)\nsum(range(10))").unwrap();

    assert_eq!(output.result, "45");
    assert_eq!(output.stdout, "out\n");
    assert_eq!(output.stderr, "err\n");
}
