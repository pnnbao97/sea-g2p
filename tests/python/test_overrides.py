"""Caller-supplied readings for tokens whose meaning depends on the domain."""
import unicodedata

import pytest

from sea_g2p import Normalizer, SEAPipeline

OVERRIDES = {"BTC": "bitcoin", "TMCP": "thương mại cổ phần", "50k": "năm mươi nghìn",
             "₿": "bitcoin", "C++": "xê cộng cộng", "đ/c": "đồng chí"}


@pytest.mark.parametrize("text,expected", [
    ("BTC tăng mạnh.", "bitcoin tăng mạnh."),
    ("(BTC)", "bitcoin"),
    ("ngân hàng TMCP Sài Gòn", "ngân hàng thương mại cổ phần sài gòn"),
    ("Cà phê 50k", "cà phê năm mươi nghìn"),
    ("giá ₿ hôm nay", "giá bitcoin hôm nay"),
    ("học C++ nhé", "học xê cộng cộng nhé"),
    ("đ/c Nguyễn Văn A", "đồng chí nguyễn văn a"),
    (unicodedata.normalize("NFD", "đ/c Tô Lâm"), "đồng chí tô lâm"),
])
def test_override_replaces_the_token(text, expected):
    assert Normalizer(overrides=OVERRIDES).normalize(text) == expected


@pytest.mark.parametrize("text", [
    "Thông tư 12/2020/TT-BTC", "truy cập btc.com", "mã ABTC", "BTCs", "btc",
    "150k", "<en>BTC</en>", "đ/cp", "không có gì",
])
def test_override_leaves_other_tokens_alone(text):
    assert Normalizer(overrides=OVERRIDES).normalize(text) == Normalizer().normalize(text)


def test_longest_key_wins_and_replacement_is_literal():
    n = Normalizer(overrides={"TP": "chốt lời", "TP HCM": "sài gòn", "XX": r"a \1 b"})
    assert n.normalize("TP HCM và TP") == "sài gòn và chốt lời"
    assert n._apply_overrides("XX") == r"a \1 b"


def test_batch_audit_and_pipeline_use_overrides():
    n = Normalizer(overrides=OVERRIDES)
    assert n.normalize(["BTC", "TMCP"]) == ["bitcoin", "thương mại cổ phần"]
    assert Normalizer().audit("₿") == ["₿"]
    assert n.audit("₿") == []
    assert SEAPipeline(overrides=OVERRIDES).run("BTC tăng") == SEAPipeline().run("bitcoin tăng")


def test_empty_overrides_change_nothing():
    assert Normalizer(overrides={}).normalize("BTC") == Normalizer().normalize("BTC")


@pytest.mark.parametrize("kwargs,exc", [
    ({"overrides": {"": "x"}}, ValueError),
    ({"overrides": {"BTC": 1}}, TypeError),
    ({"lang": "th", "overrides": {"BTC": "x"}}, ValueError),
])
def test_invalid_overrides_are_rejected(kwargs, exc):
    with pytest.raises(exc):
        Normalizer(**kwargs)


@pytest.mark.parametrize("text,expected", [
    ("$x^2$ và x", "ích bình phương và ẩn số"),
    ("$$x$$ và x", "ích và ẩn số"),
    (r"\(x\), \[x\] và x", "ích, ích và ẩn số"),
    ("Giá $50, còn $x = 2$", "giá năm mươi <en>u s d</en>, còn ích bằng hai"),
    ("x giá $50 và x giá $60", "ẩn số giá năm mươi <en>u s d</en> và ẩn số giá sáu mươi <en>u s d</en>"),
])
def test_override_leaves_formulas_alone_in_math_mode(text, expected):
    n = Normalizer(overrides={"x": "ẩn số"})
    assert n.normalize(text, math_mode=True) == expected
    assert n.normalize([text], math_mode=True) == [expected]


def test_dollar_text_is_prose_without_math_mode():
    n = Normalizer(overrides={"BTC": "bitcoin"})
    assert "bitcoin" in n.normalize("$5 BTC, $6")
