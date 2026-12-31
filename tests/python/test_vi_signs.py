"""A minus sign must survive the unit and currency passes."""
import pytest

from sea_g2p import Normalizer


@pytest.mark.parametrize("text,expected", [
    ("-5 kg", "âm năm ki lô gam"),
    ("-5kg", "âm năm ki lô gam"),
    ("-2.5 kg", "âm hai chấm năm ki lô gam"),
    ("-1.234 km", "âm một nghìn hai trăm ba mươi bốn ki lô mét"),
    ("-5.000đ", "âm năm nghìn đồng"),
    ("(-5 kg)", "âm năm ki lô gam"),
    ("từ -5 kg đến -3 kg", "từ âm năm ki lô gam đến âm ba ki lô gam"),
    # U+2212 is the typographic minus.
    ("\u22122,5°C", "âm hai phẩy năm độ xê"),
    ("\u22125", "âm năm"),
    ("5 \u2212 3", "năm trừ ba"),
    ("x \u2212 2", "ích trừ hai"),
    # Unchanged: ranges, bullets, identifiers.
    ("5-10 kg", "năm đến mười ki lô gam"),
    ("5 - 10 kg", "năm đến mười ki lô gam"),
    ("- 5 kg", "năm ki lô gam"),
    ("AB-5 kg", "<en>a b</en> năm ki lô gam"),
    ("-5%", "âm năm phần trăm"),
    ("-5", "âm năm"),
])
def test_minus_sign(text, expected):
    assert Normalizer().normalize(text) == expected


@pytest.mark.parametrize("text,expected", [
    ("Đ/c: 12 Lê Lợi", "địa chỉ, mười hai lê lợi"),
    ("Đ/C 12 Lê Lợi", "địa chỉ mười hai lê lợi"),
])
def test_capitalised_address_abbreviation(text, expected):
    assert Normalizer().normalize(text) == expected
