+++
title = "Interoperability"
description = "How open-source home energy managers such as evcc handle a § 14a EEBUS LPC limit, expiry, failsafe values and a silent control box, tested with emstest."
weight = 14

[extra]
group = "Integration and operations"
+++

This page records how third-party home energy managers respond when a
network operator's control box limits a household under § 14a EnWG over EEBUS
LPC. [emstest](@/docs/emstest.md) puts each manager, or peer, in front of a
simulated household and a simulated Steuerbox, runs five steps and reads what
the peer reports about itself. Each peer runs from a container image pinned by
tag and digest, configured for the household and trusting the box's SKI. The
results describe behaviour; they are not a statement of compliance with § 14a
EnWG.

## The five LPC steps

| Step | The box | Passes when the peer |
|---|---|---|
| limit | writes 4.2 kW for 90 s | reports the limit and brings its loadpoint under it within one control cycle |
| acknowledgement | the same write | acknowledges 4.2 kW |
| expiry | waits out the 90 s | lifts the limit by itself |
| failsafe values | writes 4.2 kW for 2 h | accepts both values |
| silence | stops its heartbeat, keeps the connection open | falls back to the failsafe 4.2 kW within LPC's heartbeat timeout |

## Reproduce the results

Running a peer needs a container runtime.

```bash
just emstest-evcc        # runs the steps and rewrites the evcc table below
just emstest-evcc check  # fails if the page records otherwise
```

CI runs the check for every peer and fails when this page differs from
what the pinned image does. From Python, set `EMSTEST_PEERS=evcc` and the `evcc` pytest
fixture gives the same peer with its own box as `evcc.box`.

## evcc results

evcc applies a § 14a limit to a circuit, so the test configuration gives its
loadpoint one; without it, evcc reports itself limited while the loadpoint
keeps drawing full current. evcc 0.321.0 intermittently refuses the failsafe
duration with SPINE error 1 ("write not approved in time by application"),
in roughly two runs out of five. The step then writes the value again, and the
run's log records how many writes it took.

<!-- emstest:interop:evcc -->
**evcc 0.321.0**, run 2026-12-13

| Step | Outcome | What the peer did |
|---|---|---|
| limit | ✅ passed | reports itself limited to 4.2 kW; its loadpoint goes from 11.0 kW to 4.1 kW within one control cycle |
| acknowledgement | ✅ passed | acknowledged 4.2 kW for 90 s |
| expiry | ✅ passed | lifts the limit when its duration ends |
| failsafe values | ✅ passed | accepts 4.2 kW for at least 2 h |
| silence | ✅ passed | falls back to the failsafe 4.2 kW within 2 min of silence |
<!-- /emstest:interop:evcc -->

## Add a peer

evcc is the only peer recorded so far. A peer is one class in `emstest.peers`
that says how to configure the manager for a household and a box, how to start
it from its pinned image and how to read its state; the five steps are shared.
