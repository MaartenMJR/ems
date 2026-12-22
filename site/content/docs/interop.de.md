+++
title = "Interoperabilität"
description = "Wie Open-Source-Energiemanager wie evcc und jEEBus eine § 14a-Grenze über EEBUS LPC, ihren Ablauf, Failsafe-Werte und eine stumme Steuerbox behandeln, mit emstest."
weight = 14

[extra]
group = "Integration and operations"
+++

**evcc 0.321.0 besteht alle sechs LPC-Schritte nach § 14a. jEEBus 1.1.0
bekommt keine SHIP-Sitzung: Beide Seiten teilen keine TLS-Cipher-Suite.**

Diese Seite hält fest, wie Energiemanager anderer Anbieter reagieren, wenn die
Steuerbox eines Netzbetreibers einen Haushalt nach § 14a EnWG über EEBUS LPC
begrenzt. [emstest](@/docs/emstest.de.md) stellt jeden Manager, die
Gegenstelle, vor einen simulierten Haushalt und eine simulierte Steuerbox,
führt sechs Schritte aus und liest, was die Gegenstelle über sich selbst meldet.
Die Ergebnisse beschreiben Verhalten; sie sind keine Aussage über die
Konformität mit § 14a EnWG.

## Die sechs LPC-Schritte {#the-six-lpc-steps}

| Schritt | Die Box | Bestanden, wenn die Gegenstelle |
|---|---|---|
| Verbindung | wartet auf die Gegenstelle und vertraut ihrem SKI | innerhalb von 30 s eine SHIP-Sitzung öffnet |
| Grenze | schreibt 4,2 kW für 90 s | die Grenze meldet und ihren Ladepunkt innerhalb eines Regelzyklus darunter bringt |
| Bestätigung | derselbe Schreibzugriff | 4,2 kW bestätigt |
| Ablauf | wartet die 90 s ab | die Grenze von selbst aufhebt |
| Failsafe-Werte | schreibt 4,2 kW für 2 h | beide Werte annimmt |
| Stille | stoppt ihren Heartbeat, hält die Verbindung offen | innerhalb des Heartbeat-Timeouts von LPC auf den Failsafe-Wert 4,2 kW zurückfällt |

Ohne Sitzung gibt es nichts zu begrenzen, deshalb beendet eine gescheiterte
Verbindung den Lauf mit dieser einen Zeile und dem Grund, den der Handshake
nennt.

## Die Ergebnisse reproduzieren {#reproduce-the-results}

Um eine Gegenstelle auszuführen, brauchst du eine Container-Laufzeit wie
Docker oder Podman. emstest startet jede Gegenstelle über testcontainers,
veröffentlicht ihre Ports nur auf Loopback und entfernt den Container am Ende
des Laufs; ein Aufräum-Container entfernt ihn auch dann, wenn der Lauf
abgebrochen wird.

```bash
just emstest-peer evcc          # führt die Schritte aus und schreibt die evcc-Tabelle unten neu
just emstest-peer jeebus check  # schlägt fehl, wenn die Seite etwas anderes festhält
```

Die CI führt die Prüfung für jede Gegenstelle aus und schlägt fehl, wenn diese
Seite von dem abweicht, was die gepinnte Gegenstelle tut. Installiere in Python
`emstest[peers]` und setze `EMSTEST_PEERS=evcc,jeebus`, dann liefern die
pytest-Fixtures `evcc` und `jeebus` jede Gegenstelle mit ihrer eigenen Box als
`evcc.box` oder `jeebus.box`.

## Ergebnisse für evcc {#evcc-results}

evcc wendet eine Grenze nach § 14a auf einen Stromkreis an, deshalb gibt die
Testkonfiguration seinem Ladepunkt einen; ohne ihn meldet evcc sich als
begrenzt, während der Ladepunkt weiter den vollen Strom zieht. evcc 0.321.0
lehnt die Failsafe-Dauer zeitweise mit SPINE-Fehler 1 ab ("write not approved
in time by application"), in etwa zwei von fünf Läufen. Der Schritt schreibt
den Wert dann erneut, und das Log des Laufs hält fest, wie viele
Schreibzugriffe es brauchte.

Die Tabelle schreibt `emstest` selbst, deshalb steht sie auf Englisch.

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

## Ergebnisse für jEEBus {#jeebus-results}

jEEBus, der Java-EEBUS-Stack des Fraunhofer ISE, tritt mit seiner Demo des
Controllable System an, der LPC-Seite eines Geräts. Es veröffentlicht kein
Image, deshalb baut emstest v1.1.0 aus dem gepinnten Commit. jEEBus bietet nur
`TLS_ECDHE_ECDSA_WITH_AES_128_CBC_SHA256` an, die Suite, die SHIP verpflichtend
macht; die Box bietet nur AES-GCM- und ChaCha20-Poly1305-Suiten an, weil ihre
TLS-Bibliothek kein CBC implementiert. Der Handshake scheitert, und das Gateway
von ems hat dieselbe Grenze ([Geräteanleitung](@/docs/devices.de.md#connect-eebus-devices)).

<!-- emstest:interop:jEEBus -->
**jEEBus 1.1.0**, run 2026-12-15

| Step | Outcome | What the peer did |
|---|---|---|
| connection | ❌ failed | no SHIP session: the TLS handshake fails (no cipher suite in common) |
<!-- /emstest:interop:jEEBus -->

## Planungs-Benchmark {#planning-benchmark}

Zusammenspiel mit einer Steuerbox sagt nichts darüber, wie gut ein Energiemanager plant. Dafür spielt ems die veröffentlichten Häuser des [SMART-HEMS-Benchmark](https://github.com/SMART-HEMS-Benchmark/smart-hems-benchmark) mit `hemsd benchmark` nach, neben Zeilen für reinen Netzbezug, Eigenverbrauch und perfekte Voraussicht auf denselben Viertelstunden: [Ergebnisse und wie man sie reproduziert](@/docs/simulation.de.md#replay-a-benchmark-scenario).

## Eine Gegenstelle hinzufügen {#add-a-peer}

Eine Gegenstelle ist eine Klasse in `emstest.peers`, die sagt, wie der Manager
für einen Haushalt und eine Box konfiguriert wird, wie er aus seinem gepinnten
Image gestartet wird und wie sein Zustand gelesen wird; die sechs Schritte sind
gemeinsam.
