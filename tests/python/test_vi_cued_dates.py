"""A two-digit year is a date only with a time word right before it."""
import unicodedata

import pytest

from sea_g2p import Normalizer

Y75 = "năm một nghìn chín trăm bảy mươi lăm"


@pytest.mark.parametrize("text,expected", [
    ("ngày 30.4.75", f"ngày ba mươi tháng tư {Y75}"),
    ("Sáng 30.4.75.", f"sáng ngày ba mươi tháng tư {Y75}."),
    # In May the pipeline folds "tháng năm năm" into one "năm", as for 1/5/2024.
    ("trưa 1/5/75", "trưa ngày một tháng năm một nghìn chín trăm bảy mươi lăm"),
    ("ngày 2/9/45", "ngày hai tháng chín năm một nghìn chín trăm bốn mươi lăm"),
    ("ngày 2/9/24", "ngày hai tháng chín năm hai nghìn không trăm hai mươi bốn"),
    (unicodedata.normalize("NFD", "ngày 30.4.75"), f"ngày ba mươi tháng tư {Y75}"),
])
def test_cued_two_digit_year(text, expected):
    assert Normalizer().normalize(text) == expected


@pytest.mark.parametrize("text,expected", [
    ("ngày 1.5", "ngày một chấm năm"),
    ("mỗi ngày 1.5 lít nước", "mỗi ngày một chấm năm lít nước"),
    ("phiên bản 30.4.75", "phiên bản ba không chấm bốn chấm bảy năm"),
])
def test_other_numbers_are_unchanged(text, expected):
    assert Normalizer().normalize(text) == expected
