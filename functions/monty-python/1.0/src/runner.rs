use monty::MontyRun;
use monty_types::{
    CollectedStreams, CompileOptions, PrintStream, PrintWriter, ResourceLimits, ResourceTracker,
};
use std::time::Duration;

const SCRIPT_NAME: &str = "main.py";
#[cfg(test)]
const MAX_RUN_TIME: Duration = Duration::from_millis(100);
#[cfg(not(test))]
const MAX_RUN_TIME: Duration = Duration::from_secs(5);

const MAX_PRINT_BYTES: usize = 1 << 20;

#[derive(Debug)]
pub struct RunResult {
    pub result: String,
    pub stdout: String,
    pub stderr: String,
}

pub fn run(code: &str) -> Result<RunResult, String> {
    let mut runner = MontyRun::new(
        code.to_owned(),
        SCRIPT_NAME,
        vec![],
        CompileOptions::default(),
    )
    .map_err(|e| e.to_string())?;

    let limits = ResourceLimits {
        max_feed_duration: Some(MAX_RUN_TIME),
        ..ResourceLimits::default()
    };
    let mut streams = CollectedStreams::default();
    let value = runner
        .run(
            vec![],
            ResourceTracker::new(limits),
            PrintWriter::CollectStreams(&mut streams, Some(MAX_PRINT_BYTES)),
        )
        .map_err(|e| e.to_string())?;

    Ok(RunResult {
        result: value.to_string(),
        stdout: stream_text(&streams, PrintStream::Stdout),
        stderr: stream_text(&streams, PrintStream::Stderr),
    })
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
        assert_eq!(run("z = [[1,2,3],[4,5,6],[7,8,9]]\n[x for y in z for x in y]").unwrap().result, "[1, 2, 3, 4, 5, 6, 7, 8, 9]");
    }

    #[test]
    fn json_works() {
        assert_eq!(run("import json\njson.dumps({'test': True})").unwrap().result, r#"{"test": true}"#);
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
