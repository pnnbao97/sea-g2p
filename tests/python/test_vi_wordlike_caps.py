"""All-caps tokens in Vietnamese text: acronyms.tsv, the long-token word rule,
Vietnamese-letter fallback, Roman numerals and the TP / CP context rules."""
import pytest

from sea_g2p import G2P, Normalizer, SEAPipeline


@pytest.fixture(scope="module")
def norm():
    return Normalizer(lang="vi")


# Unlisted, four letters or more, with a vowel: read as a word (dictionary or
# neural model), whatever its consonant clusters.
@pytest.mark.parametrize("token", [
    "REPI", "TRUST", "HOSE", "HUST", "AMDI", "LOTTE", "KOSMIK",
    "RADWIMPS", "SIGGRAPH", "KOSDAQ", "XPERIA", "KHATOCO", "TORCH",
])
def test_long_pronounceable_caps_read_as_word(norm, token):
    assert norm.normalize(f"cái {token} này") == f"cái {token.lower()} này"


# Unlisted and not word-like: Vietnamese letter names.
@pytest.mark.parametrize("token,spelled", [
    ("XYZ", "ích y dét"), ("SPK", "ét phê ca"), ("QWRT", "quy vê kép rờ tê"), ("ZBK", "dét bê ca"),
    # No vowel, or a Roman numeral: spelled even at four letters or more.
    ("TTHC", "tê tê hát xê"), ("BCHTW", "bê xê hát tê vê kép"), ("XLVIII", "ích lờ vê i i i"),
    # Listed because the model would read them as words.
    ("ISBN", "i ét bê nờ"), ("IUCN", "i u xê nờ"), ("HACCP", "hát a xê xê phê"),
])
def test_unlisted_caps_spelled_in_vietnamese(norm, token, spelled):
    assert norm.normalize(f"cái {token} này") == f"cái {spelled} này"


# Entries of acronyms.tsv, one per reading mode.
@pytest.mark.parametrize("text,expected", [
    ("mạng VNPT", "mạng vê nờ phê tê"),
    ("ngân hàng BIDV", "ngân hàng bê i đê vê"),
    ("vàng SJC", "vàng ét giây xê"),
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


# Headlines in caps without diacritics. A whole caps span is read as prose;
# when an earlier stage has already expanded one of its tokens (TP HCM, THPT,
# UBND) the span is no longer all-caps, and a caps syllable next to another
# caps syllable still reads as a word instead of a table entry or spelling.
@pytest.mark.parametrize("text,expected", [
    ("TRUNG THANH BANG", "trung thanh bang"),
    ("NGUOI DAN TRANH LUAN VE GIA XANG", "nguoi dan tranh luan ve gia xang"),
    ("THANH NIEN TP HCM KHAI MAC LE HOI", "thanh nien thành phố hồ chí minh khai mac le hoi"),
    ("HOC SINH THPT THI TOT NGHIEP", "hoc sinh trung học phổ thông thi tot nghiep"),
    ("UBND TP HA NOI THONG BAO LICH NGHI TET", "uỷ ban nhân dân thành phố ha noi thong bao lich nghi tết"),
    ("TP HCM SE CO TRUNG TAM TAI CHINH", "thành phố hồ chí minh se co trung tam tai chinh"),
])
def test_caps_headline_reads_as_words(norm, text, expected):
    assert norm.normalize(text) == expected


# Outside a caps run the table and the spelling rules still decide.
@pytest.mark.parametrize("text,expected", [
    ("bà LE ở đây", "bà lờ e ở đây"),
    ("tôi xem VTV TIN TỨC", "tôi xem vê tê vê tin tức"),
    ("giá DGC tăng", "giá đê gờ xê tăng"),
])
def test_caps_run_rule_leaves_acronyms(norm, text, expected):
    assert norm.normalize(text) == expected


# Entries added from the all-caps tokens of Vietnamese Wikipedia, one or more
# per reading mode.
@pytest.mark.parametrize("text,expected", [
    ("năm 200 TCN", "năm hai trăm trước công nguyên"),
    ("theo NĐ mới", "theo nghị định mới"),
    ("NSND Lan Hương", "nghệ sĩ nhân dân lan hương"),
    ("ngày 5 tháng Giêng ÂL", "ngày năm tháng giêng âm lịch"),
    ("thời VNCH", "thời việt nam cộng hoà"),
    ("nước CHXHCN", "nước cộng hoà xã hội chủ nghĩa"),
    ("ngân hàng TMCP", "ngân hàng thương mại cổ phần"),
    ("theo TCVN", "theo tiêu chuẩn việt nam"),
    ("mã ISSN", "mã <en>i s s n</en>"),
    ("giao thức DHCP", "giao thức <en>d h c p</en>"),
    ("kiến trúc RISC", "kiến trúc risc"),
    ("sau WWII", "sau <en>world war two</en>"),
])
def test_wikipedia_acronym_entries(norm, text, expected):
    assert norm.normalize(text) == expected


# Short programming keywords and English words, listed as words.
@pytest.mark.parametrize("token", ["IF", "FOR", "INT", "DEF", "ELSE", "NOT",
    # Common short English words, listed because three letters and fewer are
    # spelled when unlisted.
    "NEW", "BIG", "BOX", "KEY", "WIN", "HOT", "YOU", "SKY"])
def test_code_keywords_read_as_words(norm, token):
    assert norm.normalize(f"lệnh {token} này") == f"lệnh {token.lower()} này"


# Medical imaging: CT with English letters, MRI the way Vietnamese doctors say it.
@pytest.mark.parametrize("text,expected", [
    ("chụp CT", "chụp <en>c t</en>"),
    ("chụp CT Scan", "chụp <en>c t</en> scan"),
    ("chụp MRI", "chụp em rai"),
])
def test_medical_imaging(norm, text, expected):
    assert norm.normalize(text) == expected


# Readings decided in the acronym review.
@pytest.mark.parametrize("text,expected", [
    ("khối ASEAN", "khối a xê an"), ("khối NATO", "khối na tô"), ("fan MU", "fan em u"),
    ("vốn ODA", "vốn ô đê a"), ("tăng trưởng GDP", "tăng trưởng gờ đê phê"),
    ("vốn FDI", "vốn ép đê i"), ("phim HD", "phim hát đê"), ("tia UV", "tia u vê"),
    ("phòng HR", "phòng hát rờ"), ("ngân hàng MB", "ngân hàng em bê"),
    ("file 100 MB", "file một trăm megabyte"), ("ổ cứng 2 TB", "ổ cứng hai terabyte"),
    ("xe BMW", "xe bi em đúp"), ("tổ chức APEC", "tổ chức a péc"), ("cơ quan NASA", "cơ quan na sa"),
    ("số IMEI", "số i mây"), ("gửi CV", "gửi <en>c v</en>"), ("máy CNC", "máy <en>c n c</en>"),
    ("tải APP", "tải app"), ("mạng LAN", "mạng lan"),
    ("thi IELTS", "thi ai eo"), ("chứng chỉ IELTS 7.0", "chứng chỉ ai eo bảy chấm không"),
    ("anh PT ở phòng tập", "anh <en>p t</en> ở phòng tập"),
])
def test_acronym_review(norm, text, expected):
    assert norm.normalize(text) == expected


# Document codes with a lowercase tail stay whole across the hyphen.
@pytest.mark.parametrize("text,expected", [
    ("Chỉ thị 05/CT-TTg", "chỉ thị không năm trên xê tê tê tê giê"),
    ("theo QĐ-TTg", "theo qui đê tê tê giê"),
    ("Nghị định 100/2019/NĐ-CP", "nghị định một trăm trên hai nghìn không trăm mười chín trên nờ đê xê phê"),
])
def test_document_codes(norm, text, expected):
    assert norm.normalize(text) == expected
