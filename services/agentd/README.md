# agentd

Read-only advice for a fleet operator: patterns across many households that no single exact check shows, such as whether one cause accounts for most of a week's § 14a breaches. Each review reads one snapshot from `obsd`. The specialists are deterministic functions; every run, its input, its answer and every effect go into an append-only, hash-chained journal, so a finding can be replayed exactly.

Advice is a type nothing in ems consumes. A specialist's authority is derived from agentd's own and cannot widen: it can read fleet summaries and records, and it has no device-control, household-write or household-export permission.

| Specialist | Findings |
|---|---|
| `compliance-triage` | Groups § 14a breaches by date and recurring feed-in breaches by site. |
| `saving-provenance` | Reports which days support a savings estimate and whether forecast calibration has enough independent days. |

| Interface | Result |
|---|---|
| `GET /v1/advice` | the queue: what each specialist last concluded, when, over how many days, and the run that produced it |
| `/mcp` | the same queue for an agent — `list_advice`, `list_specialists` |

Reading the queue requires `hems.fleet.read`. [Configuration example](agentd.example.toml)

## Try it

```console
$ just agent-demo
```

[Agents guide](https://hupe1980.github.io/ems/docs/agents/)

## Golden run

`tests/golden/review.jsonl` is a recorded review journal with the answer each run gave. `cargo test -p agentd --test review golden` replays it strictly against the current code: a changed effect is a divergence, and a changed answer fails with its run and the first differing JSON pointer. After an intended change, re-record it with `AGENTD_BLESS_GOLDEN=1 cargo test -p agentd --test review golden` and review the diff.

## Licence

MIT OR Apache-2.0
