use crate::files::repo_root;
use std::process::Command;

/// One toolchain step: a name for the report, and a program with its arguments.
#[derive(Debug)]
struct Step {
    name: &'static str,
    program: Program,
    args: &'static [&'static str],
}

#[derive(Debug, Clone, Copy)]
enum Program {
    Cargo,
    Npm,
    /// Every Rust test: with cargo-nextest where it is installed, which runs every crate's tests at once, or else
    /// `cargo test`, one crate's after another.
    RustTests,
}

/// The toolchains' own checks, in the order a failure is cheapest to read: a new step, such as one the client
/// brings, is added here, by its kind.
const STEPS: [Step; 4] = [
    Step { name: "format (Rust)", program: Program::Cargo, args: &["fmt", "--all", "--check"] },
    Step { name: "format (Prettier)", program: Program::Npm, args: &["run", "-s", "format:check"] },
    Step {
        name: "lints (Rust)",
        program: Program::Cargo,
        args: &["clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"],
    },
    Step { name: "tests (Rust)", program: Program::RustTests, args: &[] },
];

/// The Rust tests' arguments: every crate's, each run to its end, so one run lists every failing test.
fn rust_tests(nextest: bool) -> Vec<String> {
    let args: &[&str] = if nextest {
        &["nextest", "run", "--workspace", "--locked", "--no-fail-fast"]
    } else {
        &["test", "--workspace", "--locked", "--no-fail-fast"]
    };
    words(args)
}

/// Arguments as the command takes them.
fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|&arg| arg.to_owned()).collect()
}

/// Runs each step and stops at the first that fails, naming it.
pub fn run_all() -> Result<(), String> {
    let root = repo_root();
    if !root.join("node_modules").is_dir() {
        println!("== the TypeScript tools are not installed: run `npm ci` first");
        return Err("npm ci".to_owned());
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let nextest = Command::new(&cargo).args(["nextest", "--version"]).output().is_ok_and(|out| out.status.success());
    for step in &STEPS {
        let (program, args) = match step.program {
            Program::Cargo => (cargo.as_str(), words(step.args)),
            Program::Npm => ("npm", words(step.args)),
            Program::RustTests => (cargo.as_str(), rust_tests(nextest)),
        };
        println!("== {}: {program} {}", step.name, args.join(" "));
        let passed = Command::new(program).args(&args).current_dir(&root).status().is_ok_and(|status| status.success());
        if !passed {
            println!("== {} failed", step.name);
            return Err(step.name.to_owned());
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "toolchain_tests.rs"]
mod tests;
