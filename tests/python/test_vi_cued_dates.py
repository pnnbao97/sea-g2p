"""Short dates that only the time word before them can settle."""
import unicodedata

import pytest

from sea_g2p import Normalizer

Y75 = "năm một nghìn chín trăm bảy mươi lăm"
# In May the pipeline folds "tháng năm năm" into one "năm", as for 1/5/2024.
MAY75 = "một tháng năm một nghìn chín trăm bảy mươi lăm"


@pytest.mark.parametrize("text,expected", [
    ("ngày 1.5", "ngày một tháng năm"),
    ("Ngày 1.5.", "ngày một tháng năm."),
    ("ngày 30.4.75", f"ngày ba mươi tháng tư {Y75}"),
    ("sáng 30.4.75", f"sáng ngày ba mươi tháng tư {Y75}"),
    ("trưa 1/5/75", f"trưa ngày {MAY75}"),
    ("ngày 1-5-75", f"ngày {MAY75}"),
    ("ngày 2/9/24", "ngày hai tháng chín năm hai nghìn không trăm hai mươi bốn"),
    ("nghỉ lễ ngày 30.4 và 1.5", "nghỉ lễ ngày ba mươi tháng tư và ngày một tháng năm"),
    ("từ ngày 30.4 - 3.5", "từ ngày ba mươi tháng tư đến ngày ba tháng năm"),
    ("tối 20.11 trường tổ chức", "tối ngày hai mươi tháng mười một trường tổ chức"),
    (unicodedata.normalize("NFD", "ngày 1.5"), "ngày một tháng năm"),
])
def test_cued_short_date(text, expected):
    assert Normalizer().normalize(text) == expected


@pytest.mark.parametrize("text,expected", [
    ("mỗi ngày 1.5 lít nước", "mỗi ngày một chấm năm lít nước"),
    ("uống ngày 1.5 lít", "uống ngày một chấm năm lít"),
    ("trong ngày 1.5 triệu lượt", "trong ngày một chấm năm triệu lượt"),
    ("mỗi tối 1.5", "mỗi tối một chấm năm"),
    ("trong ngày 1.5%", "trong ngày một chấm năm phần trăm"),
    ("ngày 1.15", "ngày một chấm một lăm"),
    ("chiều dài 1.5", "chiều dài một chấm năm"),
    ("giá 1.5", "giá một chấm năm"),
    ("phiên bản 30.4.75", "phiên bản ba không chấm bốn chấm bảy năm"),
])
def test_decimal_reading_is_kept(text, expected):
    assert Normalizer().normalize(text) == expected
