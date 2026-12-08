//! Pins what Python code can and cannot reach from inside the component.

use crate::runner::run;

fn result(code: &str) -> String {
    run(code).unwrap().result
}

fn error(code: &str) -> String {
    run(code).unwrap_err()
}

#[test]
fn host_access_is_not_implemented() {
    let denied = [
        ("import os\nos.listdir('.')", "Path.iterdir"),
        ("import os\nos.getenv('HOME')", "os.getenv"),
        ("import os\nos.environ", "os.environ"),
        ("open('/etc/passwd').read()", "open"),
        ("open('/tmp/x', 'w').write('hi')", "open"),
        ("import pathlib\npathlib.Path('.').exists()", "Path.exists"),
        (
            "import pathlib\npathlib.Path('/etc/passwd').read_text()",
            "Path.read_text",
        ),
    ];

    denied.iter().for_each(|(code, function)| {
        let message = error(code);
        assert!(
            message.contains(&format!("NotImplementedError: OS function '{function}'")),
            "{code}: {message}"
        );
    });
}

#[test]
fn network_and_process_modules_do_not_exist() {
    ["socket", "requests", "subprocess"]
        .iter()
        .for_each(|module| {
            let message = error(&format!("import {module}"));
            assert!(
                message.contains(&format!("No module named '{module}'")),
                "{module}: {message}"
            );
        });
}

#[test]
fn clock_and_randomness_are_available() {
    assert_eq!(result("import time\ntime.time() > 0"), "true");
    assert_eq!(
        result("import datetime\ndatetime.datetime.now().year > 2000"),
        "true"
    );
    assert_eq!(result("import random\nrandom.randint(1, 1)"), "1");
}

#[test]
fn sleep_returns_without_waiting() {
    let started = std::time::Instant::now();

    assert_eq!(result("import time\ntime.sleep(100000)"), "null");
    assert!(started.elapsed() < std::time::Duration::from_secs(1));
}

#[test]
fn script_name_is_the_only_argv_entry() {
    assert_eq!(result("import sys\nsys.argv"), r#"["main.py"]"#);
}

#[test]
fn pure_stdlib_modules_work() {
    assert_eq!(result("import math\nmath.sqrt(16)"), "4.0");
    assert_eq!(
        result(r"import re; re.findall(r'\d+', 'a1b22')"),
        r#"["1", "22"]"#
    );
    assert_eq!(
        result("import collections\ndict(collections.Counter('spam'))"),
        r#"{"s": 1, "p": 1, "a": 1, "m": 1}"#
    );
    assert_eq!(
        result("import hashlib\nhashlib.sha256(b'spam').hexdigest()"),
        r#""4e388ab32b10dc8dbc7e28144f552830adc74787c1e2c0824032078a79f227fb""#
    );
}

#[test]
fn vendored_modules_work() {
    assert_eq!(
        result("import colorsys\ncolorsys.rgb_to_hsv(1, 0, 0)"),
        "[0.0, 1.0, 1]"
    );
}
