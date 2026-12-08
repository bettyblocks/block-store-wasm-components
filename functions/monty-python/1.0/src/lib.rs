mod bindings {
    wit_bindgen::generate!({ generate_all });

    use crate::MontyPython;
    export!(MontyPython);
}

use crate::bindings::exports::betty_blocks::monty_python::monty_python::Guest;

mod runner;

struct MontyPython;

impl Guest for MontyPython {
    fn run(code: String) -> Result<String, String> {
        let result = runner::run(&code)?;

        Ok(serde_json::json!({ "value": result.value, "stdout": result.stdout }).to_string())
    }
}
