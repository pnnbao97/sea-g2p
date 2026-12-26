import pytest

from sea_g2p import Normalizer

# A sign in front of a currency symbol, and in Thai in front of a percentage or
# a temperature, used to be deleted: "-$5" read as plain five dollars.
CASES = [
    ("vi", "-$5", "âm năm <en>u s d</en>"),
    ("vi", "−$5", "âm năm <en>u s d</en>"),
    ("vi", "lỗ -€2,5 triệu", "lỗ âm hai phẩy năm triệu euro"),
    ("vi", "(-£3)", "âm ba pound"),
    ("vi", "-₫5000", "âm năm nghìn đồng"),
    ("vi", "giá -¥100.", "giá âm một trăm yên."),
    ("th", "-5°C", "ลบ ห้า องศาเซลเซียส"),
    ("th", "-5 °C", "ลบ ห้า องศาเซลเซียส"),
    ("th", "-5%", "ลบ ห้า เปอร์เซ็นต์"),
    ("th", "(-5%)", "ลบ ห้า เปอร์เซ็นต์"),
    ("th", "-$5", "ลบ ห้า ดอลลาร์"),
    ("th", "-฿500", "ลบ ห้าร้อย บาท"),
    ("id", "-$5", "minus dolar lima"),
    ("id", "-€5", "minus euro lima"),
    ("id", "-Rp5.000", "minus lima ribu rupiah"),
    ("id", "saldo -Rp 5.000", "saldo minus lima ribu rupiah"),
]


@pytest.mark.parametrize("lang,text,expected", CASES)
def test_sign_is_read(lang, text, expected):
    assert Normalizer(lang=lang).normalize(text) == expected


@pytest.mark.parametrize(
    "lang,text,minus",
    [
        # a dash that is not a sign must not turn into one
        ("vi", "$5-$10", "âm"),
        ("vi", "- $5", "âm"),
        ("th", "- 5%", "ลบ"),  # a list bullet
        ("id", "- Rp5.000", "minus"),
        ("id", "A-Rp5.000", "minus"),
    ],
)
def test_other_dashes_are_not_signs(lang, text, minus):
    assert minus not in Normalizer(lang=lang).normalize(text)


@pytest.mark.parametrize(
    "lang,text,expected",
    [
        ("th", "10 -20", "สิบ ถึง ยี่สิบ"),
        ("th", "ราคา 100 -200 บาท", "ราคา หนึ่งร้อย ถึง สองร้อย บาท"),
        ("th", "อุณหภูมิ 20 -25 องศา", "อุณหภูมิ ยี่สิบ ถึง ยี่สิบห้า องศา"),
        ("id", "10 -20", "sepuluh sampai dua puluh"),
        ("id", "harga 100 -200 rupiah", "harga seratus sampai dua ratus rupiah"),
        ("id", "naik 1 -2%", "naik satu sampai dua persen"),
        ("th", "10   -20", "สิบ ถึง ยี่สิบ"),
        ("th", "๑๐ -๒๐", "สิบ ถึง ยี่สิบ"),
        ("id", "10\t-20", "sepuluh sampai dua puluh"),
        ("id", "10-20", "sepuluh sampai dua puluh"),
        ("id", "10 - 20", "sepuluh sampai dua puluh"),
        ("th", "10 -20 = -10", "สิบ ลบ ยี่สิบ เท่ากับ ลบ สิบ"),
        ("id", "10 -20 = -10", "sepuluh minus dua puluh sama dengan minus sepuluh"),
        ("th", "อุณหภูมิ -20", "อุณหภูมิ ลบ ยี่สิบ"),
        ("id", "suhu -20", "suhu minus dua puluh"),
        ("th", "10 (-20)", "สิบ ลบ ยี่สิบ"),
        ("id", "10 (-20)", "sepuluh minus dua puluh"),
        ("th", "10 -20, 30 -40", "สิบ ถึง ยี่สิบ , สามสิบ ถึง สี่สิบ"),
        ("id", "10 -20, 30 -40", "sepuluh sampai dua puluh , tiga puluh sampai empat puluh"),
        ("th", "10, -20", "สิบ , ลบ ยี่สิบ"),
        ("id", "10, -20", "sepuluh , minus dua puluh"),
    ],
)
def test_range_is_not_a_unary_sign(lang, text, expected):
    assert Normalizer(lang=lang).normalize(text) == expected
