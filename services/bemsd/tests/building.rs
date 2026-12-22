//! The Mietshaus day, judged from its journal as an operator would read it.

use serde_json::Value;
use std::collections::BTreeMap;
use std::process::Command;

/// A three-phase charge point at the 6 A of IEC 61851: below it, nothing.
const WALLBOX_FLOOR_W: i64 = 4_140;
const DEVICES: [&str; 7] = [
    "waermepumpe",
    "wallbox-1",
    "wallbox-2",
    "wallbox-3",
    "wallbox-4",
    "wallbox-5",
    "wallbox-6",
];

fn day() -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_bemsd"))
        .args(["building", "--json"])
        .output()
        .expect("bemsd runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).expect("one JSON document")
}

fn journal(day: &Value) -> &[Value] {
    day["journal"].as_array().expect("a journal")
}

fn in_instruction(day: &Value, at: &str) -> bool {
    let (from, until) = (
        day["instruction_from"].as_str().unwrap(),
        day["instruction_until"].as_str().unwrap(),
    );
    (from..until).contains(&at)
}

/// Each device's limit as it stood after every journalled instant.
fn limits_over_time(day: &Value) -> Vec<(String, BTreeMap<String, i64>)> {
    let mut now = BTreeMap::new();
    let mut steps: Vec<(String, BTreeMap<String, i64>)> = Vec::new();
    for e in journal(day) {
        let at = e["at"].as_str().unwrap().to_owned();
        now.insert(
            e["device"].as_str().unwrap().to_owned(),
            e["limit_w"].as_i64().unwrap(),
        );
        match steps.last_mut() {
            Some((t, state)) if *t == at => state.clone_from(&now),
            _ => steps.push((at, now.clone())),
        }
    }
    steps
}

#[test]
fn the_devices_draw_within_the_instruction() {
    let day = day();
    let instruction = day["instruction_w"].as_i64().unwrap();
    // `[BK6-22-300 A1 4.5.2]`: 4,2 kW and six more devices at a simultaneity of
    // 0,55, none of them a heat-pump group above 11 kW.
    assert_eq!(instruction, 18_060);
    let peak = day["controllable_peak_w"].as_i64().unwrap();
    assert!(
        peak <= instruction,
        "the meters saw {peak} W under {instruction} W"
    );
}

#[test]
fn a_wallbox_is_off_or_at_its_floor() {
    let day = day();
    for e in journal(&day) {
        let device = e["device"].as_str().unwrap();
        let limit = e["limit_w"].as_i64().unwrap();
        if device.starts_with("wallbox") && e["confirmed"] == true {
            assert!(
                limit == 0 || limit >= WALLBOX_FLOOR_W,
                "{device} told {limit} W at {}",
                e["at"]
            );
        }
    }
}

#[test]
fn the_lowest_priority_waits_while_the_budget_is_short() {
    let day = day();
    let steps = limits_over_time(&day);
    let window: Vec<_> = steps
        .iter()
        .filter(|(at, _)| in_instruction(&day, at))
        .collect();
    assert!(!window.is_empty(), "the instruction changed something");
    let (_, first) = window[0];
    assert!(
        first["wallbox-1"] > 0 || first["wallbox-2"] > 0,
        "a priority-1 car keeps its power first: {first:?}"
    );
    for (at, limits) in &window {
        assert_eq!(limits["wallbox-5"], 0, "priority 3 charges at {at}");
    }
}

#[test]
fn a_station_that_does_not_confirm_is_counted_at_its_nameplate() {
    let day = day();
    let entries: Vec<_> = journal(&day)
        .iter()
        .filter(|e| e["device"] == "wallbox-6")
        .collect();
    assert_eq!(entries.len(), 1, "it is counted once, then not commanded");
    assert_eq!(entries[0]["confirmed"], false);
    assert_eq!(entries[0]["limit_w"], 11_000);
    assert!(
        entries[0]["reason"]
            .as_str()
            .unwrap()
            .contains("not confirmed"),
        "the journal says why"
    );
}

#[test]
fn the_journal_names_devices_and_nothing_else() {
    let day = day();
    for e in journal(&day) {
        let keys: Vec<_> = e.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, ["at", "confirmed", "device", "limit_w", "reason"]);
        let device = e["device"].as_str().unwrap();
        assert!(DEVICES.contains(&device), "{device} is not a device id");
    }
}

#[test]
fn the_journal_is_the_same_on_every_run() {
    assert_eq!(day(), day());
}
