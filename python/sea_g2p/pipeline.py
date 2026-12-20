from .normalizer import Normalizer
from .g2p import G2P

class SEAPipeline:
    """Normalization followed by phonemization, for ``lang`` in ("vi", "th", "id").

    ``overrides`` is passed to :class:`Normalizer` (Vietnamese only).
    """

    def __init__(self, lang="vi", overrides=None):
        self.lang = lang
        self.normalizer = Normalizer(lang=lang, overrides=overrides)
        self.g2p = G2P(lang=lang)
    
    def run(self, text: str | list[str], punc_norm: bool = False, *, prefer_vi: bool = False, math_mode: bool = False) -> str | list[str]:
        """
        Run the full text-to-phoneme pipeline: normalization followed by phonemization.
        If a list of strings is provided, processing is done in parallel.

        If ``punc_norm`` is True, trailing punctuation is normalized during the
        normalization step (sentence ends with a single "."; a short sentence —
        fewer than 5 words — is forced to "."). The phonemes therefore carry the
        normalized terminal punctuation through to the output.
        Set math_mode=True to read marked Vietnamese formulas.
        With ``prefer_vi=True``, an isolated shared Vietnamese/English word
        uses its Vietnamese reading. The default behavior is unchanged.
        """
        if math_mode and self.lang != "vi":
            raise ValueError("math_mode is supported only for Vietnamese")
        if not text:
            return "" if isinstance(text, str) else []
        if self.lang in ("th", "id"):
            # The Thai and Indonesian front ends normalize internally, so
            # calling the normalizer here as well would run the numeric and
            # abbreviation stages twice. For Thai it would also break the ๆ
            # repetition mark, which needs boundaries that only exist after
            # segmentation.
            return self.g2p.convert(text)
        normalized_text = self.normalizer.normalize(text, punc_norm=punc_norm, math_mode=math_mode)
        phonemes = self.g2p.convert(normalized_text, prefer_vi=prefer_vi)
        return phonemes
