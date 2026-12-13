+++
title = "S2 flexibility and external managers"
description = "Connect an aggregator or external energy manager to ems over S2 (EN 50491-12-2), choose a control type and follow an instruction from acceptance to execution."
weight = 10

[extra]
group = "Control and metering"
+++

ems lets an external energy manager, such as an aggregator or a building's own manager, steer household devices over S2, the open flexibility protocol standardised as EN 50491-12-2. The gateway acts as the **Resource Manager**: it describes each asset and how flexible it is. The external **Customer Energy Manager** (CEM) picks one of the control types the asset offers and sends instructions. The household keeps the last word: its overrides take precedence over the manager, and the guard enforces § 14a, § 9 and fuse limits on every instruction. [S2 in brief](@/docs/background.md#s2-and-sunspec-talking-to-devices-and-to-other-managers).

## The five control types

| Control type | What the Resource Manager describes | Household example |
|---|---|---|
| FRBC · Fill Rate Based Control | A store's fill level and the rates at which it can change | Battery or hot-water store |
| PEBC · Power Envelope Based Control | A permitted power range over time | Inverter curtailment or EV charging |
| OMBC · Operation Mode Based Control | A choice between discrete operating modes | SG Ready heat pump |
| PPBC · Power Profile Based Control | When a programme with a known power profile should start | Dishwasher |
| DDBC · Demand Driven Based Control | Actuators meeting a changing demand | Heat pump serving a reported demand |

Which types a resource offers depends on its measurements and installed assets. A charger with a connected car and an energy deadline can describe more than an empty charging port. Read the offered control types and execution status of each resource.

## Connect a manager

1. Enable S2 in the gateway configuration:

   ```toml
   [s2]
   enabled = true
   # Seconds until a stale instruction expires and local planning resumes.
   instruction_for_secs = 900
   # Seconds between measurement reports to the connected manager.
   report_every_secs = 5
   ```

2. Create a named manager credential using the household credential and the gateway certificate verified during commissioning. The token is returned once:

   ```sh
   curl --cacert hems.pem -X PUT -H "Authorization: Bearer $HEMS_TOKEN" \
     https://hems.local:8080/v1/managers/aggregator
   ```

3. Store the token in the manager and connect to `wss://hems.local:8080/s2/{asset}`, replacing `{asset}` with the configured asset ID. Each connection negotiates one resource.

The household lists managers with `GET /v1/managers`, rotates a token with another `PUT`, and withdraws access with `DELETE /v1/managers/{name}`. [Credential and route reference](@/docs/api.md).

## Follow an instruction

The gateway offers S2 JSON `v1.0.0` and `0.0.2-beta`, and the manager chooses. The manager then selects a control type, receives the resource description and submits instructions.

| Situation | Gateway's answer |
|---|---|
| Any message | A `ReceptionStatus` |
| A selection or instruction naming a control type, actuator or operation mode the resource did not offer | `INVALID_CONTENT` with the broken rule, for example `S2-RMD-001`; the manager may select again |
| A power envelope element that is not whole watts, or whose lower limit is above its upper | `INVALID_CONTENT` |
| A message before the handshake | The session ends |
| An instruction with a future execution time | Queued, up to 192 waiting instructions; `STARTED` when it is due |
| An instruction superseded or impossible to deliver | `ABORTED`; resuming needs a new instruction |

A power envelope is followed step by step, each element for its own duration, and bounds nothing after its last step. An instruction holds for 15 minutes by default (`instruction_for_secs`), so a manager that stops talking stops deciding and local planning resumes.

`ACCEPTED` means the gateway will carry the instruction out, not that it has. Follow the later instruction status and the device measurements to establish what happened. The guard still enforces site limits on each tick, and a household override still has priority. For example, the virtual battery reports its current fill level but aborts a power request, because its pack controls itself; a manager should record that outcome even though the instruction was accepted.

## Interoperability

The S2 wire model comes from the `s2-kit` crate. CI checks a live, authenticated WebSocket session against a pinned version of the upstream S2 Analyzer, including a battery fill reading and the outcome for an asset the gateway does not drive. [S2 Analyzer](https://github.com/flexiblepower/s2-analyzer) · [Control authority](@/docs/architecture.md#the-arbiter).
