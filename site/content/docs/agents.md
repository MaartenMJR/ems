+++
title = "Agents and MCP"
description = "Connect AI agents to ems fleet data over read-only MCP tools, and run agentd's deterministic compliance and savings reviews with scoped credentials."
weight = 16

[extra]
meta_title = "Agents and MCP for energy data"
group = "Integration and operations"
+++

AI agents can read ems fleet data through the Model Context Protocol (MCP), and `agentd` runs scheduled reviews over it. Neither can change anything in a household: every exposed tool is read-only, and no tool switches a device, sets a limit or changes a schedule. MCP is an open protocol through which a language-model client discovers and calls tools on a server; in ems, fleet daemons mount it at `/mcp` behind the same credentials as their HTTP API.

## How MCP tools are restricted

Each tool declares its autonomy level in `_meta["x-mcp"].level`, and its `readOnlyHint` annotation must agree with that level. The levels are `read` and `propose`; there is no level that acts. A daemon refuses to start its MCP surface if any tool lacks a level or contradicts it. Every tool ems ships is `read`.

An MCP call runs with the caller's own credential, so an agent sees exactly what that credential may see. [Access control](@/docs/security.md#fleet-access).

## Try a review

From the repository root, run the local review example:

```sh
just agent-demo
```

Each finding carries its observation window, the affected sites and the journal run it came from. A cluster of breaches on the same day is a reason to inspect that day's commands; it does not establish which device caused a breach.

## Review specialists

`agentd`'s specialists are deterministic Rust functions. They run without a language model, so a review gives the same result for the same input.

| Specialist | What it reports |
|---|---|
| `compliance-triage` | Below-minimum commands grouped by date, recurring feed-in breaches grouped by site, and overlap between breaches and periods without a plan |
| `saving-provenance` | Which days contributed to a savings estimate, which were excluded, and whether the forecast sample is large enough for calibration |

Each review reads one fleet summary from `obsd` with a tenant-scoped operator credential, and both specialists receive the same snapshot. The journal records the input and a run identifier so that any result can be replayed. Back up the journal before upgrading `agentd`.

## Read the advice queue

`GET /v1/advice`, with an operator credential holding `hems.fleet.read`, returns the latest findings and which specialists have run. A specialist with no completed review has no result yet. With MCP enabled, `/mcp` exposes the same queue as the tools `list_advice` and `list_specialists`.

Findings are advice for an operator to investigate with the fleet tools. `agentd` has no path to device controls, cannot obtain `hems.export.read` and cannot write evidence. [Fleet services](@/docs/services.md).

## Configure agentd

Set these keys in `agentd.toml`:

| Key | Meaning |
|---|---|
| `obsd` | The `obsd` API to read fleet summaries from |
| `obsd_token` | A credential holding `hems.fleet.read` at `obsd`, as a secret reference such as `env:EMS_AGENTD_OBSD_TOKEN` |
| `tenant` | Whose households to review. `"*"` is every household the deployment knows, which suits a single tenant only; a shared deployment names a tenant and lists its sites under `[tenants]`. |
| `journal` | A persistent path for the replay journal |
| `review_every_s` | The review interval; the example uses 21600 (six hours) |
| `[[operators]]` | The operator credentials that may read `/v1/advice`. With none, the reviews still run and are journaled, but nothing is served. |
| `[mcp]` | Off in the example. Set `enabled = true` and a `token` to mount `/mcp`. |

[Example configuration](https://github.com/hupe1980/ems/blob/main/services/agentd/agentd.example.toml).
