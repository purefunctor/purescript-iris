use crate::summary::*;

fn successful_initial_build(color: bool) -> String {
    let inputs = vec!["Application".to_owned(), "Library".to_owned()];
    render_watch_summary(
        WatchSummary {
            timestamp: "12:34:56",
            initial: true,
            changed_inputs: &inputs,
            duration: Duration::from_micros(12_500),
            outcome: WatchOutcome::Succeeded,
        },
        color,
    )
}

fn rebuild_with_diagnostics(color: bool) -> String {
    let inputs = vec!["Application".to_owned()];
    render_watch_summary(
        WatchSummary {
            timestamp: "12:35:01",
            initial: false,
            changed_inputs: &inputs,
            duration: Duration::from_secs_f64(1.25),
            outcome: WatchOutcome::Diagnostics,
        },
        color,
    )
}

fn failed_rebuild(color: bool) -> String {
    render_watch_summary(
        WatchSummary {
            timestamp: "12:35:02",
            initial: false,
            changed_inputs: &[],
            duration: Duration::from_millis(2),
            outcome: WatchOutcome::Failed,
        },
        color,
    )
}

fn waiting_for_inputs(color: bool) -> String {
    let inputs = vec!["src/Main.purs".to_owned()];
    render_watch_summary(
        WatchSummary {
            timestamp: "12:35:03",
            initial: false,
            changed_inputs: &inputs,
            duration: Duration::ZERO,
            outcome: WatchOutcome::Waiting,
        },
        color,
    )
}

fn rebuild_with_truncated_inputs(color: bool) -> String {
    let long_inputs = vec![
        "First".to_owned(),
        "Second\nModule".to_owned(),
        "Third".to_owned(),
        "Fourth".to_owned(),
        "Fifth".to_owned(),
    ];
    render_watch_summary(
        WatchSummary {
            timestamp: "12:35:04",
            initial: false,
            changed_inputs: &long_inputs,
            duration: Duration::ZERO,
            outcome: WatchOutcome::Succeeded,
        },
        color,
    )
}

#[test]
fn successful_initial_build_has_reviewable_plain_output() {
    let output = successful_initial_build(false);

    insta::with_settings!({ omit_expression => true }, {
        insta::assert_snapshot!("watch_initial_success_plain", output);
    });
}

#[test]
fn rebuild_with_diagnostics_has_reviewable_plain_output() {
    let output = rebuild_with_diagnostics(false);

    insta::with_settings!({ omit_expression => true }, {
        insta::assert_snapshot!("watch_diagnostics_plain", output);
    });
}

#[test]
fn failed_rebuild_has_reviewable_plain_output() {
    let output = failed_rebuild(false);

    insta::with_settings!({ omit_expression => true }, {
        insta::assert_snapshot!("watch_failure_plain", output);
    });
}

#[test]
fn waiting_for_inputs_has_reviewable_plain_output() {
    let output = waiting_for_inputs(false);

    insta::with_settings!({ omit_expression => true }, {
        insta::assert_snapshot!("watch_waiting_plain", output);
    });
}

#[test]
fn rebuild_with_truncated_inputs_has_reviewable_plain_output() {
    let output = rebuild_with_truncated_inputs(false);

    insta::with_settings!({ omit_expression => true }, {
        insta::assert_snapshot!("watch_truncated_inputs_plain", output);
    });
}

#[test]
fn successful_initial_build_has_reviewable_colored_output() {
    let output = successful_initial_build(true);

    insta::with_settings!({ omit_expression => true }, {
        insta::assert_debug_snapshot!("watch_initial_success_colored", output);
    });
}

#[test]
fn rebuild_with_diagnostics_has_reviewable_colored_output() {
    let output = rebuild_with_diagnostics(true);

    insta::with_settings!({ omit_expression => true }, {
        insta::assert_debug_snapshot!("watch_diagnostics_colored", output);
    });
}

#[test]
fn failed_rebuild_has_reviewable_colored_output() {
    let output = failed_rebuild(true);

    insta::with_settings!({ omit_expression => true }, {
        insta::assert_debug_snapshot!("watch_failure_colored", output);
    });
}

#[test]
fn waiting_for_inputs_has_reviewable_colored_output() {
    let output = waiting_for_inputs(true);

    insta::with_settings!({ omit_expression => true }, {
        insta::assert_debug_snapshot!("watch_waiting_colored", output);
    });
}

#[test]
fn rebuild_with_truncated_inputs_has_reviewable_colored_output() {
    let output = rebuild_with_truncated_inputs(true);

    insta::with_settings!({ omit_expression => true }, {
        insta::assert_debug_snapshot!("watch_truncated_inputs_colored", output);
    });
}
