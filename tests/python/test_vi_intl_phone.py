"""A +84 number is read figure by figure, whatever separates its groups."""
import pytest

from sea_g2p import Normalizer

LANDLINE = "cộng tám bốn, hai tám, một hai ba bốn, năm sáu bảy tám"
MOBILE = "cộng tám bốn, chín một hai, ba bốn năm, sáu bảy tám"


@pytest.mark.parametrize("text,expected", [
    ("+84-28-1234-5678", LANDLINE),
    ("+84.28.1234.5678", LANDLINE),
    ("Hotline +84-28-1234-5678.", f"hotline {LANDLINE}."),
    ("+84-912-345-678", MOBILE),
    # Unchanged: spaced numbers, and dashes without the country code.
    ("+84 912 345 678", MOBILE),
    ("028-1234-5678", "không hai tám, một hai ba bốn, năm sáu bảy tám"),
    ("5 - 3", "năm đến ba"),
])
def test_country_code_phone_number(text, expected):
    assert Normalizer().normalize(text) == expected
