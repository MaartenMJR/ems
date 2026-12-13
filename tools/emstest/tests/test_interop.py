"""The interop suite against evcc from its pinned image.

Runs with ``EMSTEST_PEERS=evcc`` and a container runtime; skipped otherwise.
Takes about four minutes: the silent-box step waits out evcc's two-minute
heartbeat timeout.
"""

from __future__ import annotations

import stat

from emstest import interop


def test_evcc_goes_through_the_five_steps(evcc):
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
    evcc.close()  # the fixture's close after this is a no-op
    assert not directory.exists()
