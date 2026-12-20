"""Keep dotted four-place decimals distinct from Vietnamese month/year dates."""

import unicodedata

import pytest

from sea_g2p import Normalizer


@pytest.mark.parametrize(
    ("text", "expected"),
    [
        ("giá 1.1200 hôm nay", "giá một chấm một hai không không hôm nay"),
        ("giá 1.0850 hôm nay", "giá một chấm không tám năm không hôm nay"),
        ("giá 1.1801 hôm nay", "giá một chấm một tám không một hôm nay"),
        ("giá 1.2162 hôm nay", "giá một chấm hai một sáu hai hôm nay"),
        (
            "tỷ giá giảm từ 1.1200 về 1.1150",
            "tỷ giá giảm từ một chấm một hai không không về một chấm một một năm không",
        ),
        ("1.1899", "một chấm một tám chín chín"),
        ("1.2101", "một chấm hai một không một"),
        ("1.1900", "tháng một năm một nghìn chín trăm"),
        ("1.2026", "tháng một năm hai nghìn không trăm hai mươi sáu"),
        ("1.2100", "tháng một năm hai nghìn một trăm"),
        ("tháng 1.1200", "tháng một năm một nghìn hai trăm"),
        ("1/1200", "tháng một năm một nghìn hai trăm"),
        ("1-1200", "tháng một năm một nghìn hai trăm"),
        ("13.1200", "mười ba chấm một hai không không"),
        (
            "30.04.1975",
            "ngày ba mươi tháng tư năm một nghìn chín trăm bảy mươi lăm",
        ),
        ("phiên bản 2.1200.3", "phiên bản hai chấm một hai không không chấm ba"),
    ],
)
def test_dotted_month_year_disambiguation(text, expected):
    assert Normalizer(lang="vi").normalize(text) == expected


@pytest.mark.parametrize("form", ["NFC", "NFD"])
def test_punctuation_only_token_keeps_the_explicit_month_cue(form):
    text = unicodedata.normalize(form, "tháng 🗓️ 1.1200")
    result = Normalizer(lang="vi").normalize(text)
    assert "một năm một nghìn hai trăm" in result
    assert "chấm" not in result
