# obsd

The fleet's report collector: it receives each household gateway's signed day report and serves fleet summaries to operators and to `agentd`. A grid-limit breach keeps its site and date.

| Endpoint | Result |
|---|---|
| `POST /v1/days` | a box reports a day (signed) |
| `GET /v1/fleet` | the summary, with breaches as a list |
| `GET /v1/sites/{site}` | one household's recent days |
| `/mcp` | the same answers for an agent, authorised as its own caller |

Submissions use the Standard Webhooks SDK and its five-minute replay window. Each site needs a distinct `whsec_<standard Base64>` key shared with its gateway. Generate 32 random bytes per key (the accepted range is 24–64 bytes). Add a second key for that site during rotation. Configure site secrets and report retention in [obsd.example.toml](obsd.example.toml). [Fleet services guide](https://hupe1980.github.io/ems/docs/services/)

## Household reads

The [household portal](../portald/README.md) reads daily energy history from `GET /v1/me/history` and the latest departure receipt from `GET /v1/me/departure`. Configure a separate server-side credential per household in `[customer_tokens]`; each read resolves the site from that credential.

The gateway sends a departure receipt as a signed CloudEvent to `POST /v1/departures`. The collector keeps the latest one per site, and an empty receipt returns HTTP 204.

## Licence

MIT OR Apache-2.0
