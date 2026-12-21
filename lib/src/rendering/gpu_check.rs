//! Runs checks that need a real OpenGL context inside `cargo test`.
//!
//! Macroquad opens one window per process, so the checks of a suite run together in a child
//! process: the test re-executes its own binary with `ARMADA_GPU_SUITE` set, the child opens a
//! hidden-size window and runs every check, and the parent asserts that the child passed. Where no
//! display is reachable the suite is skipped; in CI it runs on Mesa's llvmpipe under xvfb.

use std::panic::AssertUnwindSafe;
use std::process::Command;

use futures::FutureExt;
use futures::future::LocalBoxFuture;
use macroquad::prelude::*;

/// Set in the child process that owns the GL context.
const CHILD: &str = "ARMADA_GPU_SUITE";

/// Set to `1` (CI does) to fail instead of skip when there is no display.
const REQUIRED: &str = "ARMADA_GPU_REQUIRED";

/// One check of a suite: a name and the async code that draws and asserts (it may await frames).
pub type Check = (&'static str, fn() -> LocalBoxFuture<'static, ()>);

fn has_display() -> bool {
    std::env::var_os("DISPLAY").is_some_and(|value| !value.is_empty())
}

/// Runs `checks` in a GL context: the test `test_name` of this binary is its own parent and child.
pub fn run_suite(test_name: &str, checks: &[Check]) {
    if std::env::var_os(CHILD).is_some() {
        run_in_window(checks);
        return;
    }
    if !has_display() {
        assert!(
            std::env::var_os(REQUIRED).is_none(),
            "{REQUIRED} is set but there is no DISPLAY (run under xvfb-run)"
        );
        eprintln!("skipped {test_name}: no DISPLAY (run under xvfb-run with Mesa)");
        return;
    }
    let exe = std::env::current_exe().expect("the test binary's own path");
    let output = Command::new(exe)
        .args(["--exact", test_name, "--nocapture", "--test-threads=1"])
        .env(CHILD, "1")
        .output()
        .expect("spawning the GL child");
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "GL checks failed:\n{log}");
    eprintln!("{log}");
}

fn run_in_window(checks: &[Check]) {
    let conf = Conf {
        window_title: "gpu checks".to_owned(),
        window_width: 320,
        window_height: 200,
        ..Default::default()
    };
    let checks = checks.to_vec();
    macroquad::Window::from_config(conf, async move {
        let mut failed = 0;
        for (name, check) in checks {
            match AssertUnwindSafe(check()).catch_unwind().await {
                Ok(()) => println!("gpu check ok: {name}"),
                Err(_) => {
                    println!("gpu check FAILED: {name}");
                    failed += 1;
                }
            }
        }
        std::process::exit(i32::from(failed > 0));
    });
}

#[cfg(test)]
#[path = "gpu_check.test.rs"]
mod tests;
