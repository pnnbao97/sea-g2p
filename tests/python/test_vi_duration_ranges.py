import pytest

from sea_g2p import Normalizer


@pytest.fixture(scope="module")
def normalizer():
    return Normalizer(lang="vi")


# "5-7 ngày" counts days; it used to read as "ngày năm tháng bảy ngày".
@pytest.mark.parametrize(
    "text,expected",
    [
        ("5-7 ngày", "năm đến bảy ngày"),
        ("Giao hàng mất 3-5 ngày.", "giao hàng mất ba đến năm ngày."),
        ("sau 1-2 ngày", "sau một đến hai ngày"),
        ("nghỉ 1-2 tuần, rồi đi làm", "nghỉ một đến hai tuần, rồi đi làm"),
        ("bảo hành 3-6 tháng", "bảo hành ba đến sáu tháng"),
        ("kinh nghiệm 5-10 năm", "kinh nghiệm năm đến mười năm"),
        ("10-12 ngày tới", "mười đến mười hai ngày tới"),
    ],
)
def test_duration_range(normalizer, text, expected):
    assert normalizer.normalize(text) == expected


@pytest.mark.parametrize(
    "text,expected",
    [
        ("ngày 2-9", "ngày hai tháng chín"),
        ("lễ 2-9", "lễ ngày hai tháng chín"),
        ("dịp 2-9 năm nay", "dịp ngày hai tháng chín năm nay"),
        ("kỷ niệm ngày 2-9", "kỷ niệm ngày hai tháng chín"),
        ("2-9 năm nay", "ngày hai tháng chín năm nay"),
    ],
)
def test_dates_stay_dates(normalizer, text, expected):
    assert normalizer.normalize(text) == expected
