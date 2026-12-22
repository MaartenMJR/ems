"""A lost curtailment is a failure.

evcc PR 36772: a template PV meter stopped curtailing and nothing said so.
Here no HEMS runs at all, so every limit planted on the household is lost,
and the test that sets one has to fail, naming it.
"""

from __future__ import annotations

import pytest

import emstest as et


def full_roof(**kwargs: object) -> et.House:
    # A full battery cannot soak up the surplus, so the export is the roof's.
    return et.House(clock="manual", sun_kw=8, load_kw=0.5, soc=1.0, **kwargs)


def test_a_feed_in_limit_no_device_takes_fails_naming_it():
    with pytest.raises(et.LostLimit) as lost:
        with full_roof() as house:
            house.wait(5)
            house.feed_in_cap_kw = 4
            set_at = house.now
            house.wait(60)
    message = str(lost.value)
    assert "feed-in limit of 4 kW" in message
    assert f"set at {set_at:%H:%M:%S}" in message
    assert [limit.kw for limit in lost.value.limits] == [4]


def test_a_14a_limit_no_device_takes_fails_naming_it():
    with pytest.raises(et.LostLimit) as lost:
        with et.House(clock="manual", battery_kwh=0, load_kw=6) as house:
            house.limit_import(4.2)
            house.wait(60)
    assert "§ 14a limit of 4.2 kW" in str(lost.value)
    assert lost.value.limits[0].kind == "§ 14a"


def test_a_limit_the_household_keeps_passes():
    with et.House(clock="manual", battery_kwh=0, load_kw=2) as house:
        house.limit_import(4.2)
        house.wait(60)
        house.assert_limits_taken()


def test_a_limit_lifted_before_its_response_time_is_not_judged():
    with et.House(clock="manual", battery_kwh=0, load_kw=6) as house:
        house.limit_import(4.2, response=20)
        house.wait(10)
        house.limit_import(None)
        house.wait(60)
    assert house.limits[0].lifted_at is not None


def test_a_limit_with_a_duration_ends_on_its_own():
    with et.House(clock="manual", battery_kwh=0, load_kw=6) as house:
        house.limit_import(4.2, response=20, lasts=10)
        house.wait(60)


def test_the_response_time_is_the_tests_to_state():
    with pytest.raises(et.LostLimit, match="within 5 s"):
        with et.House(clock="manual", battery_kwh=0, load_kw=6) as house:
            house.limit_import(4.2, response=5)
            house.wait(30)
