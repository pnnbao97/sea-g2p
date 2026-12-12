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
