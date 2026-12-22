+++
title = "Interoperability"
description = "How open-source home energy managers such as evcc and jEEBus handle a § 14a EEBUS LPC limit, expiry, failsafe values and a silent control box, tested with emstest."
weight = 14

[extra]
group = "Integration and operations"
+++

**evcc 0.321.0 passes all six § 14a LPC steps. jEEBus 1.1.0 gets no SHIP
session: the two sides share no TLS cipher suite.**

This page records how third-party home energy managers respond when a network
operator's control box limits a household under § 14a EnWG over EEBUS LPC.
[emstest](@/docs/emstest.md) puts each manager, or peer, in front of a
simulated household and Steuerbox, runs six steps and reads what the peer
reports about itself. The results describe behaviour; they are not a statement
of compliance with § 14a EnWG.

## The six LPC steps

| Step | The box | Passes when the peer |
|---|---|---|
| connection | listens for the peer, trusting its SKI | opens a SHIP session within 30 s |
| limit | writes 4.2 kW for 90 s | reports the limit and brings its loadpoint under it within one control cycle |
| acknowledgement | the same write | acknowledges 4.2 kW |
| expiry | waits out the 90 s | lifts the limit by itself |
| failsafe values | writes 4.2 kW for 2 h | accepts both values |
| silence | stops its heartbeat, keeps the connection open | falls back to the failsafe 4.2 kW within LPC's heartbeat timeout |

Without a session there is nothing to limit, so a failed connection ends the
run with that one row and the reason the handshake gave.

## Reproduce the results

Running a peer needs a container runtime such as Docker or Podman. emstest
starts each peer through testcontainers, publishes its ports on loopback only
and removes the container when the run ends; a reaper container removes it
even when the run is killed.

```bash
just emstest-peer evcc          # runs the steps and rewrites the evcc table below
just emstest-peer jeebus check  # fails if the page records otherwise
```

CI runs the check for every peer and fails when this page differs from
what the pinned peer does. From Python, install `emstest[peers]`, set
`EMSTEST_PEERS=evcc,jeebus`, and the `evcc` and `jeebus` pytest fixtures give
each peer with its own box as `evcc.box` or `jeebus.box`.

## evcc results

evcc applies a § 14a limit to a circuit, so the test configuration gives its
loadpoint one; without it, evcc reports itself limited while the loadpoint
keeps drawing full current. evcc 0.321.0 intermittently refuses the failsafe
duration with SPINE error 1 ("write not approved in time by application"),
in roughly two runs out of five. The step then writes the value again, and the
run's log records how many writes it took.

<!-- emstest:interop:evcc -->
**evcc 0.321.0**, run 2026-12-15

| Step | Outcome | What the peer did |
|---|---|---|
| connection | ✅ passed | opens a SHIP session with the box over mutual TLS |
| limit | ✅ passed | reports itself limited to 4.2 kW; its loadpoint goes from 11.0 kW to 4.1 kW within one control cycle |
| acknowledgement | ✅ passed | acknowledged 4.2 kW for 90 s |
| expiry | ✅ passed | lifts the limit when its duration ends |
| failsafe values | ✅ passed | accepts 4.2 kW for at least 2 h |
| silence | ✅ passed | falls back to the failsafe 4.2 kW within 2 min of silence |
<!-- /emstest:interop:evcc -->

## jEEBus results

jEEBus, the Java EEBUS stack of Fraunhofer ISE, stands in with its
Controllable System demo, the LPC side of a device. It publishes no image, so
emstest builds v1.1.0 from its pinned commit. jEEBus offers only
`TLS_ECDHE_ECDSA_WITH_AES_128_CBC_SHA256`, the suite SHIP marks as mandatory;
the box offers only AES-GCM and ChaCha20-Poly1305 suites, because its TLS
library implements no CBC. The handshake fails, and ems's gateway has the same
limit ([device guide](@/docs/devices.md#connect-eebus-devices)).

<!-- emstest:interop:jEEBus -->
**jEEBus 1.1.0**, run 2026-12-15

| Step | Outcome | What the peer did |
|---|---|---|
| connection | ❌ failed | no SHIP session: the TLS handshake fails (no cipher suite in common) |
<!-- /emstest:interop:jEEBus -->

## Planning benchmark

Interoperability with a control box says nothing about how well a manager
plans. For that, ems replays the published
[SMART-HEMS-Benchmark](https://github.com/SMART-HEMS-Benchmark/smart-hems-benchmark)
houses with `hemsd benchmark`, beside grid-only, self-consumption and
perfect-foresight rows on the same quarter hours:
[results and how to reproduce them](@/docs/simulation.md#replay-a-benchmark-scenario).

## Add a peer

A peer is one class in `emstest.peers` that says how to configure the manager
for a household and a box, how to start it from its pinned image and how to
read its state; the six steps are shared.
