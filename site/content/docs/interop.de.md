+++
title = "Interoperabilität"
description = "Wie Open-Source-Energiemanager wie evcc eine § 14a-Grenze über EEBUS LPC, ihren Ablauf, Failsafe-Werte und eine stumme Steuerbox behandeln, mit emstest."
weight = 14

[extra]
group = "Integration and operations"
+++

Diese Seite hält fest, wie Energiemanager anderer Anbieter reagieren, wenn die
Steuerbox eines Netzbetreibers einen Haushalt nach § 14a EnWG über EEBUS LPC
begrenzt. [emstest](@/docs/emstest.de.md) stellt jeden Manager, die
Gegenstelle, vor einen simulierten Haushalt und eine simulierte Steuerbox,
führt fünf Schritte aus und liest, was die Gegenstelle über sich selbst meldet.
Jede Gegenstelle läuft aus einem Container-Image, das per Tag und Digest
gepinnt ist, konfiguriert für den Haushalt und mit Vertrauen in den SKI der
Box. Die Ergebnisse beschreiben Verhalten; sie sind keine Aussage über die
Konformität mit § 14a EnWG.

## Die fünf LPC-Schritte {#the-five-lpc-steps}

| Schritt | Die Box | Bestanden, wenn die Gegenstelle |
|---|---|---|
| Grenze | schreibt 4,2 kW für 90 s | die Grenze meldet und ihren Ladepunkt innerhalb eines Regelzyklus darunter bringt |
| Bestätigung | derselbe Schreibzugriff | 4,2 kW bestätigt |
| Ablauf | wartet die 90 s ab | die Grenze von selbst aufhebt |
| Failsafe-Werte | schreibt 4,2 kW für 2 h | beide Werte annimmt |
| Stille | stoppt ihren Heartbeat, hält die Verbindung offen | innerhalb des Heartbeat-Timeouts von LPC auf den Failsafe-Wert 4,2 kW zurückfällt |

## Die Ergebnisse reproduzieren {#reproduce-the-results}

Um eine Gegenstelle auszuführen, brauchst du eine Container-Laufzeit.

```bash
just emstest-evcc        # führt die Schritte aus und schreibt die evcc-Tabelle unten neu
just emstest-evcc check  # schlägt fehl, wenn die Seite etwas anderes festhält
```

Die CI führt die Prüfung für jede Gegenstelle aus und schlägt fehl, wenn diese
Seite von dem abweicht, was das gepinnte Image tut. Setze in Python
`EMSTEST_PEERS=evcc`, dann liefert die pytest-Fixture `evcc` dieselbe
Gegenstelle mit ihrer eigenen Box als `evcc.box`.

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
**evcc 0.321.0**, run 2026-12-13

| Step | Outcome | What the peer did |
|---|---|---|
| limit | ✅ passed | reports itself limited to 4.2 kW; its loadpoint goes from 11.0 kW to 4.1 kW within one control cycle |
| acknowledgement | ✅ passed | acknowledged 4.2 kW for 90 s |
| expiry | ✅ passed | lifts the limit when its duration ends |
| failsafe values | ✅ passed | accepts 4.2 kW for at least 2 h |
| silence | ✅ passed | falls back to the failsafe 4.2 kW within 2 min of silence |
<!-- /emstest:interop:evcc -->

## Eine Gegenstelle hinzufügen {#add-a-peer}

evcc ist bisher die einzige erfasste Gegenstelle. Eine Gegenstelle ist eine
Klasse in `emstest.peers`, die sagt, wie der Manager für einen Haushalt und
eine Box konfiguriert wird, wie er aus seinem gepinnten Image gestartet wird
und wie sein Zustand gelesen wird; die fünf Schritte sind gemeinsam.
