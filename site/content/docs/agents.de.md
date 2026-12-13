+++
title = "Agenten und MCP"
description = "Verbinde KI-Agenten über schreibgeschützte MCP-Tools mit den Flottendaten von ems und nutze die deterministischen Compliance-Auswertungen von agentd."
weight = 16

[extra]
meta_title = "Agenten und MCP für Energiedaten"
group = "Integration and operations"
+++

KI-Agenten können die Flottendaten von ems über das Model Context Protocol (MCP) lesen, und `agentd` führt darauf geplante Auswertungen aus. Keiner von beiden kann in einem Haushalt etwas ändern: Jedes angebotene Tool ist schreibgeschützt, und kein Tool schaltet ein Gerät, setzt eine Grenze oder ändert einen Fahrplan. MCP ist ein offenes Protokoll, über das ein Sprachmodell-Client Tools auf einem Server findet und aufruft; in ems binden die Flotten-Daemons es unter `/mcp` ein, hinter denselben Zugangsdaten wie ihre HTTP-API.

## Wie MCP-Tools eingeschränkt sind {#how-mcp-tools-are-restricted}

Jedes Tool deklariert seine Autonomiestufe in `_meta["x-mcp"].level`, und seine Annotation `readOnlyHint` muss zu dieser Stufe passen. Die Stufen sind `read` und `propose`; eine Stufe, die handelt, gibt es nicht. Ein Daemon startet seine MCP-Schnittstelle nicht, wenn einem Tool die Stufe fehlt oder es ihr widerspricht. Jedes Tool, das ems mitbringt, ist `read`.

Ein MCP-Aufruf läuft mit den eigenen Zugangsdaten des Aufrufers, sodass ein Agent genau das sieht, was diese Zugangsdaten sehen dürfen. [Zugriffskontrolle](@/docs/security.de.md#fleet-access).

## Eine Auswertung ausprobieren {#try-a-review}

Führe im Wurzelverzeichnis des Repositorys das lokale Auswertungsbeispiel aus:

```sh
just agent-demo
```

Jeder Befund trägt sein Beobachtungsfenster, die betroffenen Standorte und den Journal-Lauf, aus dem er stammt. Eine Häufung von Verstößen am selben Tag ist ein Grund, die Befehle dieses Tages zu prüfen; sie belegt nicht, welches Gerät einen Verstoß verursacht hat.

## Spezialisten für Auswertungen {#review-specialists}

Die Spezialisten von `agentd` sind deterministische Rust-Funktionen. Sie laufen ohne Sprachmodell, sodass eine Auswertung für dieselbe Eingabe dasselbe Ergebnis liefert.

| Spezialist | Was er meldet |
|---|---|
| `compliance-triage` | Befehle unter der Mindestleistung, nach Datum gruppiert, wiederkehrende Verstöße gegen die Einspeisebegrenzung, nach Standort gruppiert, und Überschneidungen zwischen Verstößen und Zeiträumen ohne Plan |
| `saving-provenance` | Welche Tage zu einer Ersparnisschätzung beigetragen haben, welche ausgeschlossen wurden und ob die Prognosestichprobe für eine Kalibrierung groß genug ist |

Jede Auswertung liest eine Flottenübersicht von `obsd` mit mandantenbezogenen Betreiber-Zugangsdaten, und beide Spezialisten erhalten denselben Schnappschuss. Das Journal hält die Eingabe und eine Laufkennung fest, sodass sich jedes Ergebnis erneut abspielen lässt. Sichere das Journal, bevor du `agentd` aktualisierst.

## Die Hinweis-Warteschlange lesen {#read-the-advice-queue}

`GET /v1/advice` liefert mit Betreiber-Zugangsdaten, die `hems.fleet.read` haben, die neuesten Befunde und welche Spezialisten gelaufen sind. Ein Spezialist ohne abgeschlossene Auswertung hat noch kein Ergebnis. Mit aktiviertem MCP bietet `/mcp` dieselbe Warteschlange als die Tools `list_advice` und `list_specialists` an.

Befunde sind Hinweise, denen ein Betreiber mit den Flottenwerkzeugen nachgeht. `agentd` hat keinen Weg zu Gerätesteuerungen, kann `hems.export.read` nicht erlangen und kann keine Nachweise schreiben. [Flottendienste](@/docs/services.de.md).

## agentd konfigurieren {#configure-agentd}

Setze diese Schlüssel in `agentd.toml`:

| Schlüssel | Bedeutung |
|---|---|
| `obsd` | Die `obsd`-API, aus der Flottenübersichten gelesen werden |
| `obsd_token` | Zugangsdaten mit `hems.fleet.read` bei `obsd`, als Secret-Referenz wie `env:EMS_AGENTD_OBSD_TOKEN` |
| `tenant` | Wessen Haushalte ausgewertet werden. `"*"` sind alle Haushalte, die das Deployment kennt, was nur für einen einzelnen Mandanten passt; ein geteiltes Deployment nennt einen Mandanten und listet seine Standorte unter `[tenants]`. |
| `journal` | Ein dauerhafter Pfad für das Replay-Journal |
| `review_every_s` | Das Auswertungsintervall; das Beispiel nutzt 21600 (sechs Stunden) |
| `[[operators]]` | Die Betreiber-Zugangsdaten, die `/v1/advice` lesen dürfen. Ohne sie laufen die Auswertungen weiter und werden ins Journal geschrieben, aber nichts wird ausgeliefert. |
| `[mcp]` | Im Beispiel aus. Setze `enabled = true` und ein `token`, um `/mcp` einzubinden. |

[Beispielkonfiguration](https://github.com/hupe1980/ems/blob/main/services/agentd/agentd.example.toml).
