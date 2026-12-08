mod bindings {
    wasmtime_testing_helper::bindgen!("main");

    wasmtime_testing_helper::setup!(Main);
}

fn run(code: &str) -> Result<String, String> {
    let harness = bindings::harness();
    let mut component = bindings::instantiate(harness);

    component
        .component
        .betty_blocks_monty_python_monty_python()
        .call_run(&mut component.store, code)
        .unwrap()
}

#[test]
fn it_returns_the_value_and_stdout_as_json() {
    let result = run("print('hi')\nsum(range(10))").unwrap();

    assert_eq!(result, r#"{"stdout":"hi\n","value":"45"}"#);
}

#[test]
fn it_serves_spam_spam_bacon_and_spam() {
    let menu = "menu = ['SPAM', 'SPAM', 'BACON', 'AND', 'SPAM']\nprint(' '.join(menu))\nmenu.count('SPAM')";

    let result = run(menu).unwrap();

    assert_eq!(
        result,
        r#"{"stdout":"SPAM SPAM BACON AND SPAM\n","value":"3"}"#
    );
}

#[test]
fn it_returns_an_error_for_invalid_python() {
    assert!(run("def (").is_err());
}
