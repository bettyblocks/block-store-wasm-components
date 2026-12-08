mod bindings {
    wit_bindgen::generate!({ generate_all });

    use crate::MontyPython;
    export!(MontyPython);
}

use crate::bindings::exports::betty_blocks::monty_python::monty_python::{Guest, Output};

mod runner;

#[cfg(test)]
mod sandbox_tests;

struct MontyPython;

impl Guest for MontyPython {
    fn run(code: String) -> Result<Output, String> {
        runner::run(&code).map(|run| Output {
            result: run.result,
            stdout: run.stdout,
            stderr: run.stderr,
        })
    }
}
