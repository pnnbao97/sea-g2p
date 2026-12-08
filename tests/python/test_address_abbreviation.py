"""Address abbreviation and currency-per-unit text must stay distinct."""

import unicodedata

import pytest

from sea_g2p import Normalizer


@pytest.mark.parametrize(
    ("text", "expected"),
    [
        ("đ/c", "địa chỉ"),
        ("(đ/c), đ/c.", "địa chỉ, địa chỉ."),
        ("đ/c Nguyễn Văn A", "địa chỉ nguyễn văn a"),
        ("đ/cp", "đ trên cp"),
        ("đ/cc", "đ trên cc"),
        ("đ/cổ phiếu", "đ trên cổ phiếu"),
        (unicodedata.normalize("NFD", "đ/cổ phiếu"), "đ trên cổ phiếu"),
        ("đ/cân", "đ trên cân"),
        ("đ/cây", "đ trên cây"),
        ("đ/chai", "đ trên chai"),
        ("đ/con", "đ trên con"),
        ("đ/kg", "đ trên ki lô gam"),
        ("đ/lít", "đ trên lít"),
        ("đ/tấn", "đ trên tấn"),
        ("mã xđ/c", "mã xđ trên xê"),
    ],
)
def test_address_abbreviation_is_a_whole_token(text, expected):
    assert Normalizer().normalize(text) == expected
