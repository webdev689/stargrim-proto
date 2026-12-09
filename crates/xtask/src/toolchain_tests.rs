use super::{STEPS, rust_tests};

/// A step's kind: its name before the toolchain it names, `lints` for `lints (Rust)`.
fn kind(name: &str) -> &str {
    name.split(" (").next().unwrap_or(name)
}

#[test]
fn every_step_has_a_name_of_its_own() {
    let mut names: Vec<_> = STEPS.iter().map(|step| step.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), STEPS.len(), "{names:?}");
}

#[test]
fn format_comes_before_lints_and_lints_before_tests() {
    let order = ["format", "lints", "tests"];
    let ranks: Vec<usize> =
        STEPS.iter().filter_map(|step| order.iter().position(|each| *each == kind(step.name))).collect();
    assert!(ranks.is_sorted(), "{:?}", STEPS.iter().map(|step| step.name).collect::<Vec<_>>());
    for each in order {
        assert!(STEPS.iter().any(|step| kind(step.name) == each), "{each}");
    }
}

#[test]
fn the_rust_tests_run_every_crate_to_its_end_with_nextest_or_without() {
    assert_eq!(rust_tests(true), ["nextest", "run", "--workspace", "--locked", "--no-fail-fast"]);
    assert_eq!(rust_tests(false), ["test", "--workspace", "--locked", "--no-fail-fast"]);
}
