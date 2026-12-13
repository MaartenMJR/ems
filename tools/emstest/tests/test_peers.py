"""The peer profile and the interop record, without a container."""

from __future__ import annotations

import http.server
import threading
from datetime import UTC, date, datetime
from pathlib import Path

import pytest

from emstest import interop
from emstest.peers import (
    EVCC_IMAGE,
    Image,
    _no_pem,
    evcc_configuration,
    evcc_observation,
    get_json,
)

PEM = "-----BEGIN PRIVATE KEY-----\nMIGHAgEAMBMG\n-----END PRIVATE KEY-----"


def test_the_evcc_image_is_pinned_by_digest():
    assert Image(EVCC_IMAGE).tag == "0.321.0"
    with pytest.raises(ValueError, match="sha256 digest"):
        Image("evcc/evcc:0.321.0")
    with pytest.raises(ValueError, match="sha256 digest"):
        Image("evcc/evcc:latest@sha256:abc")


def test_the_configuration_names_both_skis_a_circuit_and_no_zero_failsafe():
    yaml = evcc_configuration(
        certificate="-----BEGIN CERTIFICATE-----\nAA\n-----END CERTIFICATE-----",
        key=PEM,
        box_ski="ab" * 20,
        household="host.docker.internal:15020",
        units={"inverter": 1, "meter": 2, "battery": 3},
    )
    assert f"ski: {'ab' * 20}" in yaml
    assert "circuit: main" in yaml and "circuits:" in yaml
    assert "failsafeproductionpower: 0\n" not in yaml
    assert "host: host.docker.internal\n    port: 15020" in yaml
    assert "id: 2" in yaml and "id: 1" in yaml


def test_evccs_state_becomes_an_observation():
    seen = evcc_observation(
        {
            "hems": {"status": {"dimmed": True, "maxConsumptionPower": 4200}},
            "grid": {"power": -1500},
            "pvPower": 3000,
            "loadpoints": [{"offeredCurrent": 6, "phasesActive": 3}],
        }
    )
    assert seen.limited is True and seen.limit_kw == 4.2
    assert seen.grid_kw == -1.5 and seen.pv_kw == 3.0
    assert seen.offered_kw == pytest.approx(4.14)


def test_what_the_peer_does_not_show_is_none():
    seen = evcc_observation({"result": {"hems": {"status": {"dimmed": "yes"}}}})
    assert seen.limited is None and seen.limit_kw is None and seen.grid_kw is None


def test_a_failure_message_carries_no_key():
    assert "PRIVATE KEY" not in _no_pem(f"evcc said:\n{PEM}\nthen stopped")


class _Server(http.server.BaseHTTPRequestHandler):
    body = b"{}"
    stall = False

    def do_GET(self) -> None:
        if self.stall:
            threading.Event().wait(3)
        try:
            self.send_response(200)
            self.end_headers()
            self.wfile.write(self.body)
        except OSError:
            pass  # the client gave up first, as it should

    def log_message(self, *_: object) -> None:
        pass


@pytest.fixture
def serve():
    servers = []

    def start(body: bytes = b"{}", stall: bool = False) -> str:
        handler = type("H", (_Server,), {"body": body, "stall": stall})
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        servers.append(server)
        return f"http://127.0.0.1:{server.server_address[1]}/"

    yield start
    for server in servers:
        server.shutdown()
        server.server_close()


def test_a_stalled_peer_times_out(serve):
    with pytest.raises(TimeoutError):
        get_json(serve(stall=True), timeout=1)


def test_an_oversized_state_is_refused(serve):
    with pytest.raises(ValueError, match="larger than"):
        get_json(serve(body=b'"' + b"x" * (2 << 20) + b'"'))


def _record(outcome: str = "passed", observed: str = "lifts the limit") -> interop.Record:
    record = interop.Record("evcc", "0.321.0", date(2026, 12, 13))
    for step in interop.STEPS:
        record.results.append(interop.StepResult(step, outcome, observed, seconds=1.0))  # type: ignore[arg-type]
    return record


def test_the_table_holds_the_suites_words_only():
    text = _record().markdown()
    assert "<script" not in text and "| expiry | ✅ passed | lifts the limit |" in text
    assert "**evcc 0.321.0**" in text


def test_peer_markup_cannot_reach_the_table():
    # The record is built from the suite's words; a peer's strings are never
    # read into an Observation, so markup in them has nowhere to go.
    seen = evcc_observation(
        {
            "hems": {"status": {"dimmed": "<script>alert(1)</script>"}},
            "siteTitle": "<img src=x onerror=alert(1)>",
        }
    )
    assert all(not isinstance(v, str) for v in vars(seen).values())


def test_check_names_a_changed_outcome_and_ignores_timings(tmp_path: Path):
    page = tmp_path / "interop.md"
    page.write_text("# Interop\n")
    interop.write(page, _record())
    assert interop.check(page, _record()) == []
    again = _record()
    again.results = [
        interop.StepResult(r.step, r.outcome, r.observed, seconds=99.0) for r in again.results
    ]
    assert interop.check(page, again) == []
    broken = _record()
    broken.results[2] = interop.StepResult("expiry", "failed", "still reports the limit")
    assert any("expiry" in d for d in interop.check(page, broken))


def test_writing_twice_replaces_the_block(tmp_path: Path):
    page = tmp_path / "interop.md"
    page.write_text("# Interop\n\nIntro.\n")
    interop.write(page, _record())
    interop.write(page, _record())
    assert page.read_text().count("<!-- emstest:interop:evcc -->") == 1
    assert datetime.now(UTC)  # the date in the header is not compared
