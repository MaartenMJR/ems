//! `check-guard-inputs`: the guard reads the meters, never the plan.
//!
//! A safety gate that shares the proposer's evidence approves what the proposer
//! approves: with the same corrupted telemetry, 95 % of unsafe requests passed a
//! gate that an evidence-independent one held to 3.1 % (arXiv:2611.15363). The
//! guard's only view of the present is `SiteState`, built from measurements, and
//! this keeps it so: its source may not name a type that carries a plan, a
//! desire, a forecast, a proposal or advice.

use std::path::Path;

use anyhow::{Result, bail};

/// The guard plane: the bounds and how shared limits are split.
const GUARD: &[&str] = &[
    "crates/ems-realtime/src/guard.rs",
    "crates/ems-realtime/src/allocate.rs",
];

/// What the planner, an agent or a forecast hands on; none of it is evidence.
const FORBIDDEN: &[&str] = &[
    "Plan",
    "SlotPlan",
    "AssetTarget",
    "Desire",
    "Desires",
    "Forecast",
    "Proposal",
    "Advice",
];

pub fn check_guard_inputs(root: &Path) -> Result<()> {
    let mut problems = Vec::new();
    for path in GUARD {
        let text = std::fs::read_to_string(root.join(path))?;
        problems.extend(
            names_in(&text)
                .into_iter()
                .map(|(line, name)| format!("{path}:{line}: names `{name}`")),
        );
    }
    if problems.is_empty() {
        println!(
            "check-guard-inputs: the guard names no plan, desire, forecast, proposal or advice"
        );
        return Ok(());
    }
    eprintln!(
        "check-guard-inputs: the guard reaches for what the planner believes instead of what the meters say:"
    );
    for p in &problems {
        eprintln!("  {p}");
    }
    bail!(
        "{} reference(s) from the guard to planning types",
        problems.len()
    )
}

/// Every forbidden identifier in code, with its line; comments and the test module are skipped.
fn names_in(text: &str) -> Vec<(usize, &'static str)> {
    let mut found = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("#[cfg(test)]") {
            break;
        }
        let code = line.split("//").next().unwrap_or_default();
        for word in code.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if let Some(name) = FORBIDDEN.iter().find(|f| **f == word) {
                found.push((n + 1, *name));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_in_the_guard_is_named_and_a_comment_is_not() {
        let text = "use ems_core::prelude::*;\n/// Unlike a Plan, this is measured.\nfn bound(p: &Plan) {}\n#[cfg(test)]\nmod tests { fn x(_: Plan) {} }";
        assert_eq!(names_in(text), [(3, "Plan")]);
        assert!(names_in("let planned = 1; // a Plan").is_empty());
    }
}
