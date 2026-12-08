use monty::MontyRepl;
use monty_types::{
    CollectedStreams, CompileOptions, MontyObject, OsPolicy, PrintStream, PrintWriter,
    ResourceLimits, ResourceTracker, SleepMode,
};
use std::time::Duration;

const SCRIPT_NAME: &str = "main.py";
#[cfg(test)]
const MAX_RUN_TIME: Duration = Duration::from_millis(100);
#[cfg(not(test))]
const MAX_RUN_TIME: Duration = Duration::from_secs(5);

const MAX_PRINT_BYTES: usize = 1 << 20;
const RESULT_NAME: &str = "__monty_result";
const JSON_ENCODER: &str = "import json\njson.dumps(__monty_result)";

#[derive(Debug)]
pub struct RunResult {
    pub result: String,
    pub stdout: String,
    pub stderr: String,
}

pub fn run(code: &str) -> Result<RunResult, String> {
    let limits = ResourceLimits {
        max_feed_duration: Some(MAX_RUN_TIME),
        ..ResourceLimits::default()
    };
    let mut repl = MontyRepl::new(
        SCRIPT_NAME,
        ResourceTracker::new(limits),
        CompileOptions::default(),
    );
    // Sleeps do not count as execution time, so waiting would bypass the run limit.
    repl.set_os_policy(OsPolicy {
        sleep: SleepMode::Zero,
        ..OsPolicy::default()
    });

    let mut streams = CollectedStreams::default();
    let value = repl
        .feed_run(
            code,
            vec![],
            PrintWriter::CollectStreams(&mut streams, Some(MAX_PRINT_BYTES)),
        )
        .map_err(|e| e.to_string())?;

    Ok(RunResult {
        result: encode_json(&mut repl, value)?,
        stdout: stream_text(&streams, PrintStream::Stdout),
        stderr: stream_text(&streams, PrintStream::Stderr),
    })
}

// Encoded by the sandbox's own `json.dumps`, so the output follows Python's JSON rules.
fn encode_json(repl: &mut MontyRepl, value: MontyObject) -> Result<String, String> {
    let encoded = repl
        .feed_run(
            JSON_ENCODER,
            vec![(RESULT_NAME.to_owned(), value)],
            PrintWriter::Disabled,
        )
        .map_err(|e| e.to_string())?;

    String::try_from(encoded.as_ref()).map_err(|_| format!("JSON encoder returned {encoded}"))
}

fn stream_text(streams: &CollectedStreams, wanted: PrintStream) -> String {
    streams
        .entries()
        .iter()
        .filter(|(stream, _)| *stream == wanted)
        .map(|(_, text)| text.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_final_expression() {
        assert_eq!(run("1 + 2").unwrap().result, "3");
    }

    #[test]
    fn nice_list_comprehension() {
        assert_eq!(
            run("z = [[1,2,3],[4,5,6],[7,8,9]]\n[x for y in z for x in y]")
                .unwrap()
                .result,
            "[1, 2, 3, 4, 5, 6, 7, 8, 9]"
        );
    }

    #[test]
    fn encodes_a_json_string_again() {
        let result = run("import json\njson.dumps({'test': True})")
            .unwrap()
            .result;
        assert_eq!(result, r#""{\"test\": true}""#);
    }

    #[test]
    fn return_object() {
        assert_eq!(run("{'test': True}").unwrap().result, r#"{"test": true}"#);
    }

    #[test]
    fn collects_stdout() {
        assert_eq!(run("print('hi')").unwrap().stdout, "hi\n");
    }

    #[test]
    fn encodes_strings_as_json() {
        assert_eq!(run("'a\"b'").unwrap().result, r#""a\"b""#);
    }

    #[test]
    fn encodes_collections_as_json() {
        let result = run("{'a': [1, 2.5, True, None]}").unwrap().result;
        assert_eq!(result, r#"{"a": [1, 2.5, true, null]}"#);
    }

    #[test]
    fn encodes_no_value_as_json_null() {
        assert_eq!(run("x = 1").unwrap().result, "null");
    }

    #[test]
    fn rejects_values_json_cannot_encode() {
        assert!(run("{1, 2}").unwrap_err().contains("TypeError"));
    }

    #[test]
    fn separates_stderr_from_stdout() {
        let result = run("import sys\nprint('out')\nprint('err', file=sys.stderr)").unwrap();
        assert_eq!(result.stdout, "out\n");
        assert_eq!(result.stderr, "err\n");
    }

    #[test]
    fn serves_spam_spam_bacon_and_spam() {
        let menu = "i = 2\nmenu = ['SPAM'] * i + ['BACON', 'AND', 'SPAM']\nprint(' '.join(menu))\nmenu.count('SPAM')";
        let result = run(menu).unwrap();
        assert_eq!(result.stdout, "SPAM SPAM BACON AND SPAM\n");
        assert_eq!(result.result, "3");
    }

    #[test]
    fn reports_syntax_errors() {
        assert!(run("def (").is_err());
    }

    #[test]
    fn reports_runtime_errors() {
        assert!(run("1 / 0").unwrap_err().contains("ZeroDivisionError"));
    }

    #[test]
    fn stops_runaway_loops() {
        assert!(run("while True: pass").unwrap_err().contains("time limit"));
    }
}
