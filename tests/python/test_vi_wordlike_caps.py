"""All-caps tokens in Vietnamese text: acronyms.tsv, word-like fallback,
Vietnamese-letter fallback, Roman numerals and the TP / CP context rules."""
import pytest

from sea_g2p import G2P, Normalizer, SEAPipeline


@pytest.fixture(scope="module")
def norm():
    return Normalizer(lang="vi")


# Unlisted, four letters or more, pronounceable: read as a word.
@pytest.mark.parametrize("token", ["REPI", "TRUST", "HOSE", "HUST", "AMDI", "LOTTE", "KOSMIK"])
def test_long_pronounceable_caps_read_as_word(norm, token):
    assert norm.normalize(f"cái {token} này") == f"cái {token.lower()} này"


# Unlisted and not word-like: Vietnamese letter names.
@pytest.mark.parametrize("token,spelled", [
    ("XYZ", "ích y dét"), ("SPK", "ét phê ca"), ("QWRT", "quy vê kép rờ tê"), ("ZBK", "dét bê ca"),
])
def test_unlisted_caps_spelled_in_vietnamese(norm, token, spelled):
    assert norm.normalize(f"cái {token} này") == f"cái {spelled} này"


# Entries of acronyms.tsv, one per reading mode.
@pytest.mark.parametrize("text,expected", [
    ("mạng VNPT", "mạng <en>v n p t</en>"),
    ("ngân hàng BIDV", "ngân hàng <en>b i d v</en>"),
    ("vàng SJC", "vàng <en>s j c</en>"),
    ("máy LG", "máy <en>l g</en>"),
    ("kênh VTV", "kênh vê tê vê"),
    ("con OPPO", "con oppo"),
    ("OPPO A5 PRO MAX", "oppo a năm pro max"),
    ("trường THPT", "trường trung học phổ thông"),
    ("thẻ CCCD", "thẻ căn cước công dân"),
    ("ăn BBQ", "ăn bi bi kiu"),
    ("xem TV", "xem ti vi"),
    ("gửi ABBANK", "gửi <en>ab bank</en>"),
    ("dự án USAID", "dự án <en>u s</en> aid"),
    ("thi ACCA", "thi a xê xê a"),
])
def test_tsv_entries(norm, text, expected):
    assert norm.normalize(text) == expected


@pytest.mark.parametrize("text,expected", [
    ("game Hades II", "game hades hai"),
    ("em quên mang cái tai nghe Monitor III rồi", "em quên mang cái tai nghe monitor ba rồi"),
    ("Đại hội IX", "đại hội chín"),
    ("thế kỷ IV", "thế kỷ bốn"),
    ("ung thư giai đoạn IV", "ung thư giai đoạn bốn"),
    ("nhà cấp IV", "nhà cấp bốn"),
    ("Khu đô thị Anh Dũng IV", "khu đô thị anh dũng bốn"),
    ("tiêm IV kháng sinh", "tiêm i vê kháng sinh"),
    ("Truyền IV xong thì nghỉ", "truyền i vê xong thì nghỉ"),
    ("Phần VI", "phần sáu"),
    ("bộ nhận diện VI", "bộ nhận diện vi"),
    ("nền tảng Core ML", "nền tảng core <en>m l</en>"),
])
def test_roman_numerals_by_context(norm, text, expected):
    assert norm.normalize(text) == expected


@pytest.mark.parametrize("text,expected", [
    ("đi TP Hồ Chí Minh", "đi thành phố hồ chí minh"),
    ("TP. Huế đẹp", "thành phố huế đẹp"),
    ("TP.HCM", "thành phố hồ chí minh"),
    ("đặt TP ở 30 nghìn", "đặt <en>t p</en> ở ba mươi nghìn"),
    ("Công ty CP Sữa", "công ty cổ phần sữa"),
    ("tập đoàn CP", "tập đoàn <en>c p</en>"),
])
def test_tp_cp_context(norm, text, expected):
    assert norm.normalize(text) == expected


def test_chemistry_keeps_vietnamese_letters(norm):
    assert norm.normalize("hóa chất NaCl, HCN, KOH") == "hóa chất nờ a xê lờ, hát xê nờ, ca ô hát"


def test_letter_q_name():
    assert G2P(lang="vi").convert("quy") == SEAPipeline(lang="vi").run("quy")
    assert Normalizer(lang="vi").normalize("thủ tục TTHC, ban BQL") == "thủ tục tê tê hát xê, ban bê quy lờ"


# A letter ending a Vietnamese-spelled acronym stays Vietnamese even before an
# English word, while "core i chín" still follows its right anchor.
def test_trailing_letter_of_spelled_acronym_not_english():
    out = G2P(lang="vi").convert("ca bê i band")
    assert "ˈaɪ" not in out and "ˈi" in out
    assert G2P(lang="vi").convert("core i chín").split()[1] == "ˈi"
