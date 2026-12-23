import os
import re
import unicodedata
from collections.abc import Mapping
from .sea_g2p_rs import Normalizer as NormalizerRS
from .sea_g2p_rs import G2P as _RustG2P
from .sea_g2p_rs import punc_norm as _apply_punc_norm

SUPPORTED_LANGS = ("vi", "th", "id")

# Regions an override must not rewrite: the caller already chose the reading.
_MARKED = r"<en>.*?</en>|<math>.*?</math>"
# With math_mode the other formula delimiters count too. The dollar rules follow
# normalize_math_text in src/lang/vi/math.rs, so "$50 và $60" is still prose.
_MARKED_MATH = (
    _MARKED
    + r"|(?<!\\)\$\$.*?\$\$|(?<!\\)\$(?!\s)[^$]+(?<!\s)\$(?!\d)"
    + r"|\\\(.*?\\\)|\\\[.*?\\\]"
)


def _compile_overrides(overrides: Mapping[str, str]) -> tuple[dict[bool, re.Pattern], dict[str, str]]:
    table = {}
    for key, value in overrides.items():
        if not isinstance(key, str) or not isinstance(value, str):
            raise TypeError("overrides must map str to str")
        key = unicodedata.normalize("NFC", key).strip()
        if not key:
            raise ValueError("an override key must not be empty")
        table[key] = value
    # Longest first, so "TT-BTC" wins over "BTC" whatever the dict order.
    keys = "|".join(re.escape(k) for k in sorted(table, key=len, reverse=True))
    # Whole tokens only. A hyphen, dot or @ that joins the key to another word
    # makes it part of a longer token ("TT-BTC", "btc.com"), which needs a key
    # of its own.
    patterns = {
        math_mode: re.compile(
            rf"(?P<marked>{marked})|(?<!\w)(?<!\w[-.@])(?:{keys})(?!\w)(?![-.@]\w)",
            re.DOTALL,
        )
        for math_mode, marked in ((False, _MARKED), (True, _MARKED_MATH))
    }
    return patterns, table


class Normalizer:
    """
    A text normalizer for South East Asian Text-to-Speech systems.
    Converts numbers, dates, units, and special characters into readable words.

    ``lang`` selects the pipeline: ``"vi"`` for Vietnamese (17 stages, with
    English code-switching), ``"th"`` for Thai (8 stages, Thai digits,
    Buddhist-era dates), ``"id"`` for Indonesian (6 stages, rupiah, the
    period-for-thousands convention, chat contractions).

    ``overrides`` (Vietnamese only) maps a token to the text to read in its
    place, for readings that depend on the domain: ``{"BTC": "bitcoin"}``.
    Keys are case-sensitive and match whole tokens; the replacement is
    normalized like any other text. Text inside ``<en>`` and ``<math>`` is
    left alone, as is every formula when ``math_mode=True``.
    """

    def __init__(self, lang: str = "vi", overrides: Mapping[str, str] | None = None) -> None:
        if lang not in SUPPORTED_LANGS:
            raise ValueError(f"lang must be one of {SUPPORTED_LANGS}, got {lang!r}")
        if overrides and lang != "vi":
            raise ValueError("overrides are supported only for Vietnamese")
        self.lang = lang
        self._overrides = _compile_overrides(overrides) if overrides else None
        # Phoneme dictionary, used to look words up when reading paths, URLs and
        # emails inside Vietnamese sentences.
        db_path = os.path.join(os.path.dirname(__file__), "sea_g2p.bin")
        self._rs_normalizer = NormalizerRS(lang=lang, dict_path=db_path)
        # The Thai normalizer lives on the G2P object, which owns the
        # dictionary section its abbreviation and segmentation passes need.
        # Thai and Indonesian normalization lives on the G2P object, which
        # owns the dictionary sections those pipelines need.
        self._rs_lang = _RustG2P(db_path) if lang in ("th", "id") else None
    
    def _apply_overrides(self, text: str, math_mode: bool = False) -> str:
        if self._overrides is None:
            return text
        patterns, table = self._overrides
        return patterns[math_mode].sub(
            lambda m: m[0] if m["marked"] is not None else table[m[0]],
            unicodedata.normalize("NFC", text),
        )

    def normalize(self, text: str | list[str], punc_norm: bool = False, *, math_mode: bool = False) -> str | list[str]:
        """
        Normalize text or a list of texts using the Rust core.
        If a list is provided, normalization is done in parallel using Rayon.

        ``math_mode=True`` reads explicitly marked Vietnamese formulas before
        Markdown stripping and normal normalization. Unsupported formulas raise
        ``MathTextError``; the default path is unchanged.

        If ``punc_norm`` is True, the trailing punctuation is normalized after
        normalization: a sentence is forced to end with a single ".". A short
        sentence (fewer than 5 words) always ends with ".", replacing any
        existing trailing punctuation; a longer sentence only gets a "."
        appended when it does not already end with one of , . ! ?
        """
        if math_mode and self.lang != "vi":
            raise ValueError("math_mode is supported only for Vietnamese")
        if isinstance(text, list):
            return self.normalize_batch(text, punc_norm=punc_norm, math_mode=math_mode)
        if self.lang == "th":
            result = self._rs_lang.normalize_th(text)
            return _apply_punc_norm(result) if punc_norm else result
        if self.lang == "id":
            result = self._rs_lang.normalize_id(text)
            return _apply_punc_norm(result) if punc_norm else result
        return self._rs_normalizer.normalize(self._apply_overrides(text, math_mode), punc_norm, math_mode=math_mode)

    def normalize_batch(self, texts: list[str], punc_norm: bool = False, *, math_mode: bool = False) -> list[str]:
        """Normalize multiple texts in parallel using Rust's Rayon."""
        if math_mode and self.lang != "vi":
            raise ValueError("math_mode is supported only for Vietnamese")
        if not texts:
            return []
        if self.lang == "th":
            results = self._rs_lang.normalize_th_batch(texts)
            return [_apply_punc_norm(result) for result in results] if punc_norm else results
        if self.lang == "id":
            results = self._rs_lang.normalize_id_batch(texts)
            return [_apply_punc_norm(result) for result in results] if punc_norm else results
        return self._rs_normalizer.normalize_batch(
            [self._apply_overrides(t, math_mode) for t in texts], punc_norm, math_mode=math_mode)

    def audit(self, text: str) -> list[str]:
        """Report characters that normalization would drop without speaking them.

        Normalization ends by stripping every character it does not recognise.
        That keeps output clean, but a symbol whose reading was never declared
        disappears silently — the result still sounds fluent, so the loss is
        inaudible. ``10⁻³`` once came out as "mười lập phương", six orders of
        magnitude off, because the superscript minus was simply deleted.

        Returns the offending characters, de-duplicated and in order of first
        appearance; an empty list means the input is fully covered. Use it in
        tests over new corpora before shipping them.

        The audit follows ``lang``. It used to always run the Vietnamese one,
        which meant a symbol missing from the Thai or Indonesian tables was
        checked against Vietnamese rules and cleared — the guard staying
        silent in exactly the two pipelines that most needed it.
        """
        if self.lang == "th":
            return self._rs_lang.audit_th(text)
        if self.lang == "id":
            return self._rs_lang.audit_id(text)
        return self._rs_normalizer.audit(self._apply_overrides(text))
