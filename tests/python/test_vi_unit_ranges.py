import pytest

from sea_g2p import Normalizer


@pytest.fixture(scope="module")
def normalizer():
    return Normalizer(lang="vi")


# A range with the unit on both ends must read like the same range written out
# with "đến": the dash used to become "âm", part of a code ("độ câm") or nothing.
@pytest.mark.parametrize(
    "written,spelled_out",
    [
        ("Nhiệt độ 20°C-25°C.", "Nhiệt độ 20°C đến 25°C."),
        ("nhiệt độ -5°C-3°C", "nhiệt độ -5°C đến 3°C"),
        ("góc 90°-180°", "góc 90° đến 180°"),
        ("tăng 10%-20%", "tăng 10% đến 20%"),
        ("tăng 10%–20%", "tăng 10% đến 20%"),
        ("nặng 5kg-10kg", "nặng 5kg đến 10kg"),
        ("dài 5cm-10cm", "dài 5cm đến 10cm"),
        ("cao 1,5m-2m", "cao 1,5m đến 2m"),
        ("rộng 100m²-200m²", "rộng 100m² đến 200m²"),
        ("chạy 50km/h-60km/h", "chạy 50km/h đến 60km/h"),
        ("giá 5tr-10tr", "giá 5tr đến 10tr"),
        ("giá $5-$10", "giá $5 đến $10"),
        ("mở cửa 8h30-17h", "mở cửa 8h30 đến 17h"),
        ("từ 12h-14h30", "từ 12h đến 14h30"),
    ],
)
def test_range_reads_as_to(normalizer, written, spelled_out):
    assert normalizer.normalize(written) == normalizer.normalize(spelled_out)


def test_reading(normalizer):
    assert (
        normalizer.normalize("20°C-25°C")
        == "hai mươi độ xê đến hai mươi lăm độ xê"
    )


# Arithmetic, mixed units and identifiers are not ranges.
@pytest.mark.parametrize(
    "text",
    [
        "100%-30% = 70%",
        "5kg-10cm",
        "mã A5m-6m",
    ],
)
def test_not_a_range(normalizer, text):
    assert "đến" not in normalizer.normalize(text)
