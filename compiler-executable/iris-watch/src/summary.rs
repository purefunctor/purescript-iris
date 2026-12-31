use std::time::Duration;

use console::{measure_text_width, truncate_str};
use itertools::Itertools;

const WATCH_SUMMARY_WIDTH: usize = 80;
const WATCH_INPUT_DISPLAY_LIMIT: usize = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WatchOutcome {
    Succeeded,
    Diagnostics,
    Failed,
    Waiting,
}

pub struct WatchSummary<'a> {
    pub timestamp: &'a str,
    pub initial: bool,
    pub changed_inputs: &'a [String],
    pub duration: Duration,
    pub outcome: WatchOutcome,
}

pub fn render_watch_summary(summary: WatchSummary<'_>, color: bool) -> String {
    let timestamp =
        console::Style::new().cyan().dim().force_styling(color).apply_to(summary.timestamp);
    let (status, style) = match (summary.initial, summary.outcome) {
        (true, WatchOutcome::Succeeded) => ("Build succeeded", console::Style::new().green()),
        (false, WatchOutcome::Succeeded) => ("Rebuild succeeded", console::Style::new().green()),
        (true, WatchOutcome::Diagnostics) => {
            ("Build completed with diagnostics", console::Style::new().yellow())
        }
        (false, WatchOutcome::Diagnostics) => {
            ("Rebuild completed with diagnostics", console::Style::new().yellow())
        }
        (true, WatchOutcome::Failed) => ("Build failed", console::Style::new().red()),
        (false, WatchOutcome::Failed) => ("Rebuild failed", console::Style::new().red()),
        (_, WatchOutcome::Waiting) => {
            ("No input files; waiting for changes", console::Style::new().cyan())
        }
    };
    let status = style.bold().force_styling(color).apply_to(status);
    let headline = if summary.outcome == WatchOutcome::Waiting {
        format!("{timestamp}  {status}")
    } else {
        let duration = format_watch_duration(summary.duration);
        format!("{timestamp}  {status} in {duration}")
    };
    if summary.changed_inputs.is_empty() {
        return headline;
    }

    let count = summary.changed_inputs.len();
    let noun = if count == 1 { "input" } else { "inputs" };
    let action = if summary.initial { "Loaded" } else { "Changed" };
    let prefix = format!("{action} {count} {noun}: ");
    let available = WATCH_SUMMARY_WIDTH.saturating_sub(10 + measure_text_width(&prefix));
    let displayed = render_watch_inputs(summary.changed_inputs, available);
    let details =
        console::Style::new().dim().force_styling(color).apply_to(format!("{prefix}{displayed}"));
    format!("{headline}\n          {details}")
}

fn render_watch_inputs(inputs: &[String], width: usize) -> String {
    let sanitized = inputs.iter().map(|input| sanitize(input));
    let sanitized = sanitized.collect_vec();
    let mut displayed_count = inputs.len().min(WATCH_INPUT_DISPLAY_LIMIT);
    loop {
        let mut displayed = sanitized[..displayed_count].join(", ");
        let omitted = inputs.len() - displayed_count;
        if omitted > 0 {
            if !displayed.is_empty() {
                displayed.push_str(", ");
            }
            displayed.push_str(&format!("… +{omitted} more"));
        }
        if measure_text_width(&displayed) <= width || displayed_count == 0 {
            return truncate_str(&displayed, width, "…").into_owned();
        }
        displayed_count -= 1;
    }
}

fn format_watch_duration(duration: Duration) -> String {
    if duration >= Duration::from_secs(1) {
        format!("{:.2} s", duration.as_secs_f64())
    } else {
        format!("{:.2} ms", duration.as_secs_f64() * 1_000.0)
    }
}

fn sanitize(name: &str) -> String {
    name.chars().map(|character| if character.is_control() { '�' } else { character }).collect()
}

#[cfg(test)]
mod tests;
