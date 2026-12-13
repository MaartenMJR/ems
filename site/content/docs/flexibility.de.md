+++
title = "S2-Flexibilität und externe Energiemanager"
description = "Aggregator oder externen Energiemanager über S2 (EN 50491-12-2) an ems anbinden, eine Steuerungsart wählen und eine Anweisung bis zur Ausführung verfolgen."
weight = 10

[extra]
group = "Control and metering"
+++

Mit ems kann ein externer Energiemanager, etwa ein Aggregator oder der eigene Manager eines Gebäudes, Geräte im Haushalt über S2 steuern, das offene Flexibilitätsprotokoll, das als EN 50491-12-2 genormt ist. Das Gateway übernimmt die Rolle des **Resource Manager**: Es beschreibt jede Anlage und wie flexibel sie ist. Der externe **Customer Energy Manager** (CEM) wählt eine der Steuerungsarten, die die Anlage anbietet, und schickt Anweisungen. Das letzte Wort behält der Haushalt: Seine Eingriffe haben Vorrang vor dem Manager, und der Wächter setzt bei jeder Anweisung die Grenzen nach § 14a, § 9 und der Absicherung durch. [S2 in Kürze](@/docs/background.de.md#s2-and-sunspec-talking-to-devices-and-to-other-managers).

## Die fünf Steuerungsarten {#the-five-control-types}

| Steuerungsart | Was der Resource Manager beschreibt | Beispiel im Haushalt |
|---|---|---|
| FRBC · Fill Rate Based Control | Den Füllstand eines Speichers und die Raten, mit denen er sich ändern kann | Batteriespeicher oder Warmwasserspeicher |
| PEBC · Power Envelope Based Control | Einen zulässigen Leistungsbereich über die Zeit | Abregelung des Wechselrichters oder Laden des E-Autos |
| OMBC · Operation Mode Based Control | Eine Wahl zwischen diskreten Betriebsarten | Wärmepumpe mit SG Ready |
| PPBC · Power Profile Based Control | Wann ein Programm mit bekanntem Leistungsprofil starten soll | Geschirrspüler |
| DDBC · Demand Driven Based Control | Aktoren, die einen wechselnden Bedarf decken | Wärmepumpe, die einen gemeldeten Bedarf bedient |

Welche Arten eine Ressource anbietet, hängt von ihren Messwerten und den installierten Anlagen ab. Eine Wallbox mit angeschlossenem E-Auto und einer Energiefrist kann mehr beschreiben als ein leerer Ladepunkt. Lies die angebotenen Steuerungsarten und den Ausführungsstatus jeder Ressource aus.

## Einen Manager anbinden {#connect-a-manager}

1. Aktiviere S2 in der Konfiguration des Gateways:

   ```toml
   [s2]
   enabled = true
   # Sekunden, bis eine veraltete Anweisung abläuft und die lokale Planung wieder übernimmt.
   instruction_for_secs = 900
   # Sekunden zwischen zwei Messwertberichten an den verbundenen Manager.
   report_every_secs = 5
   ```

2. Lege mit dem Haushalts-Zugang und dem bei der Inbetriebnahme geprüften Zertifikat des Gateways einen benannten Manager-Zugang an. Das Token wird genau einmal zurückgegeben:

   ```sh
   curl --cacert hems.pem -X PUT -H "Authorization: Bearer $HEMS_TOKEN" \
     https://hems.local:8080/v1/managers/aggregator
   ```

3. Hinterlege das Token im Manager und verbinde dich mit `wss://hems.local:8080/s2/{asset}`, wobei du `{asset}` durch die konfigurierte Anlagen-ID ersetzt. Jede Verbindung handelt eine Ressource aus.

Der Haushalt listet die Manager mit `GET /v1/managers` auf, erneuert ein Token mit einem weiteren `PUT` und entzieht den Zugang mit `DELETE /v1/managers/{name}`. [Referenz zu Zugängen und Routen](@/docs/api.de.md).

## Eine Anweisung verfolgen {#follow-an-instruction}

Das Gateway bietet S2 JSON `v1.0.0` und `0.0.2-beta` an, und der Manager wählt. Danach wählt der Manager eine Steuerungsart, erhält die Beschreibung der Ressource und sendet Anweisungen.

| Situation | Antwort des Gateways |
|---|---|
| Jede Nachricht | Ein `ReceptionStatus` |
| Eine Auswahl oder Anweisung, die eine Steuerungsart, einen Aktor oder eine Betriebsart nennt, die die Ressource nicht angeboten hat | `INVALID_CONTENT` mit der verletzten Regel, zum Beispiel `S2-RMD-001`; der Manager darf erneut wählen |
| Ein Element einer Leistungshülle, das nicht in ganzen Watt angegeben ist oder dessen Untergrenze über der Obergrenze liegt | `INVALID_CONTENT` |
| Eine Nachricht vor dem Handshake | Die Sitzung endet |
| Eine Anweisung mit künftigem Ausführungszeitpunkt | Eingereiht, bis zu 192 wartende Anweisungen; `STARTED`, wenn sie fällig ist |
| Eine Anweisung, die ersetzt wurde oder nicht ausführbar ist | `ABORTED`; zum Fortsetzen braucht es eine neue Anweisung |

Eine Leistungshülle wird Schritt für Schritt befolgt, jedes Element für seine eigene Dauer, und nach ihrem letzten Schritt begrenzt sie nichts mehr. Eine Anweisung gilt standardmäßig 15 Minuten (`instruction_for_secs`); ein Manager, der verstummt, entscheidet also nicht mehr, und die lokale Planung übernimmt wieder.

`ACCEPTED` bedeutet, dass das Gateway die Anweisung ausführen wird, nicht, dass es sie ausgeführt hat. Verfolge den späteren Status der Anweisung und die Messwerte des Geräts, um festzustellen, was geschehen ist. Der Wächter setzt die Grenzen der Anlage weiterhin in jedem Takt durch, und ein Eingriff des Haushalts hat weiterhin Vorrang. Der virtuelle Batteriespeicher zum Beispiel meldet seinen aktuellen Füllstand, bricht eine Leistungsanforderung aber ab, weil sein Akku sich selbst regelt; ein Manager sollte dieses Ergebnis festhalten, obwohl die Anweisung angenommen wurde.

## Interoperabilität {#interoperability}

Das S2-Datenmodell kommt aus dem Crate `s2-kit`. Die CI prüft eine echte, authentifizierte WebSocket-Sitzung gegen eine festgelegte Version des S2 Analyzer aus dem Upstream-Projekt, einschließlich eines Füllstandswerts eines Batteriespeichers und des Ergebnisses für eine Anlage, die das Gateway nicht ansteuert. [S2 Analyzer](https://github.com/flexiblepower/s2-analyzer) · [Steuerungshoheit](@/docs/architecture.de.md#the-arbiter).
