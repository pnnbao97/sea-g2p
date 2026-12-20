"""Rust math API, bindings, and full normalization/G2P integration."""
import pytest
from sea_g2p import MathTextError, Normalizer, SEAPipeline, normalize_math_text, verbalize_math
from sea_g2p.sea_g2p_rs import Normalizer as RustNormalizer

@pytest.mark.parametrize("formula,spoken", [
    ("12x", "mười hai ích"), ("ab", "a bê"), (r"2\times x", "hai nhân ích"),
    (r"\sin x", "sin của ích"), (r"\cos x", "cô sin của ích"),
    (r"\tan x", "tang của ích"), (r"\log x", "lô ga rít của ích"),
    (r"\ln x", "lô ga rít tự nhiên của ích"),
    (r"\log_{12} x", "lô ga rít cơ số mười hai của ích"),
    (r"\sqrt[3]{ABC}", "căn bậc ba của a bê xê, hết căn"),
])
def test_rust_binding_and_pipeline_match_manual_text(formula, spoken):
    assert verbalize_math(formula) == spoken
    marked = f"Trong bài toán này, ta có ${formula}$."
    manual = f"Trong bài toán này, ta có {spoken}."
    for norm in [Normalizer(), RustNormalizer()]:
        assert norm.normalize(marked, math_mode=True) == norm.normalize(manual)
    pipe = SEAPipeline()
    assert pipe.run(marked, math_mode=True) == pipe.run(manual)

@pytest.mark.parametrize("norm", [Normalizer(), RustNormalizer()])
def test_batch_order_empty_items_and_errors(norm):
    inputs = ["Ta có $12x$.", "", "Ta có $ab$."]
    controls = ["Ta có mười hai ích.", "", "Ta có a bê."]
    assert norm.normalize_batch(inputs, math_mode=True) == norm.normalize_batch(controls)
    with pytest.raises(MathTextError):
        norm.normalize_batch(["$x$", "$x+$"], math_mode=True)
    with pytest.raises(MathTextError):
        norm.normalize(r"$x$ rồi $\unsupported{x}$", math_mode=True)
    assert issubclass(MathTextError, ValueError)

@pytest.mark.parametrize("lang", ["th", "id"])
def test_math_mode_rejects_other_languages(lang):
    for function, text in [(Normalizer(lang).normalize, "$x$"),
                           (Normalizer(lang).normalize_batch, []),
                           (SEAPipeline(lang).run, "")]:
        with pytest.raises(ValueError, match="Vietnamese"):
            function(text, math_mode=True)

def test_plain_prose_and_emotion_tags_are_untouched_by_span_reader():
    text = "[cười] Xin chào bạn. [thở dài]"
    assert normalize_math_text(text) == text
    norm = Normalizer()
    assert norm.normalize(text, math_mode=True) == norm.normalize(text)
    assert norm.normalize("$x^2$") == norm.normalize("$x^2$", math_mode=False)
    assert norm.normalize(["$12x$"], math_mode=True) == norm.normalize_batch(["$12x$"], math_mode=True)


def test_review_examples_with_prefer_vi():
    pipeline = SEAPipeline(lang="vi")
    marked = ["Giá $50 và $60", "Giá $50 và $x = 2,5$.", "<math>n!</math>"]
    spoken = ["Giá $50 và $60", "Giá $50 và ích bằng hai phẩy năm.", "nờ giai thừa"]
    assert pipeline.run(marked, prefer_vi=True, math_mode=True) == pipeline.run(spoken, prefer_vi=True)
    assert pipeline.run("Giá $50", math_mode=True) == pipeline.run("Giá $50")


def test_math_mode_is_keyword_only():
    pipeline = SEAPipeline(lang="vi")
    with pytest.raises(TypeError):
        pipeline.run("$x$", False, True)
    for norm in [Normalizer(), RustNormalizer()]:
        with pytest.raises(TypeError):
            norm.normalize("$x$", False, True)
        with pytest.raises(TypeError):
            norm.normalize_batch(["$x$"], False, True)


@pytest.mark.parametrize("formula,spoken", [
    (r"x \in (0,1)", "ích thuộc khoảng từ không đến một"),
    (r"x \notin (0,1)", "ích không thuộc khoảng từ không đến một"),
    ("1.234,5", "một nghìn hai trăm ba mươi bốn phẩy năm"),
])
def test_interval_and_decimal_spans(formula, spoken):
    assert normalize_math_text(f"${formula}$").strip() == spoken


@pytest.mark.parametrize("formula,spoken_form", [
    (r"x \in (0,1) \cup (2,3)", "ích thuộc khoảng từ không đến một hợp khoảng từ hai đến ba"),
    ("(0,1) ∩ (-2,3)", "khoảng từ không đến một giao khoảng từ âm hai đến ba"),
    ("(0,1) + (2,3)", "mở ngoặc không phẩy một đóng ngoặc cộng mở ngoặc hai phẩy ba đóng ngoặc"),
])
def test_compact_pairs_next_to_set_operators_are_intervals(formula, spoken_form):
    assert Normalizer().normalize(f"${formula}$", math_mode=True) == spoken_form
