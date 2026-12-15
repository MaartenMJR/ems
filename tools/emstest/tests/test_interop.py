"""The interop suite against each peer in its container.

Runs with ``EMSTEST_PEERS=evcc,jeebus`` and a container runtime; a peer not
named is skipped. evcc takes about four minutes: the silent-box step waits out
its two-minute heartbeat timeout. Each test checks the container is gone after.
"""

from __future__ import annotations

import stat

from emstest import interop


def test_evcc_goes_through_every_step(evcc):
    # evcc's key lives in a directory only the test's user can read.
    directory = evcc._dir
    assert stat.S_IMODE(directory.stat().st_mode) == 0o700
    bindings = evcc.bindings()
    assert bindings["mode"] != "host"
    assert all(
        b["HostIp"] == "127.0.0.1" for published in bindings["ports"].values() for b in published
    )
    record = interop.run(evcc, evcc.house)
    print(record.markdown())
    assert [r.step for r in record.results] == list(interop.STEPS)
    assert record.passed, record.markdown()
    container = evcc._container._running.get_wrapped_container().id
    evcc.close()  # the fixture's close after this is a no-op
    assert not directory.exists()
    assert _gone(container)


def test_jeebus_is_recorded_with_why_the_box_gets_no_session(jeebus):
    bindings = jeebus.bindings()
    assert all(
        b["HostIp"] == "127.0.0.1" for published in bindings["ports"].values() for b in published
    )
    record = interop.run(jeebus, jeebus.house)
    print(record.markdown())
    # jEEBus offers only TLS_ECDHE_ECDSA_WITH_AES_128_CBC_SHA256; the box's
    # rustls has no CBC suite. When either side changes, so does this.
    [connection] = record.results
    assert connection.outcome == "failed"
    assert "no cipher suite in common" in connection.observed
    container = jeebus._container._running.get_wrapped_container().id
    jeebus.close()
    assert _gone(container)


def _gone(container_id: str) -> bool:
    import docker
    import docker.errors

    try:
        docker.from_env().containers.get(container_id)
    except docker.errors.NotFound:
        return True
    return False
