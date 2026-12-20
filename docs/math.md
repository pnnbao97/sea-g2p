# Opt-in Vietnamese formula reading

The reader lives in `src/lang/vi/math.rs`, beside the shared Vietnamese number reader. It parses a bounded grammar; it never evaluates expressions or executes TeX.

```python
from sea_g2p import Normalizer, SEAPipeline, normalize_math_text, verbalize_math

assert verbalize_math("12x") == "mười hai ích"
assert verbalize_math("ab") == "a bê"
assert verbalize_math(r"2\times x") == "hai nhân ích"
assert verbalize_math(r"\ln x") == "lô ga rít tự nhiên của ích"

# The span reader preserves prose and emotion cues verbatim, for TTS callers
# that must expand formulas before splitting text into chunks.
text = normalize_math_text(r"[cười] Ta có $12x$ và $\sin(x)$.")

normalizer = Normalizer(lang="vi")
spoken = normalizer.normalize(r"Ta có $\frac{12}{21}$.", math_mode=True)
phones = SEAPipeline(lang="vi").run(r"Ta có $12x$.", math_mode=True)
# Lists and normalize_batch also accept math_mode=True.
```

The pure Rust API exports `verbalize_math` and `normalize_math_text` from `sea_g2p_rs::lang::vi::math`. `Normalizer::normalize_with_math` and `normalize_all_with_math` return `Result` values; existing `normalize` and `normalize_all` signatures and behavior are unchanged. Python exposes `MathTextError`, a `ValueError`, for invalid formulas.

## Grammar

Only marked spans in prose are parsed: `<math>…</math>`, `$…$`, `$$…$$`, `\(…\)` and `\[…\]`. The standalone `verbalize_math` function instead takes one formula without delimiters. Inline dollar delimiters must touch the formula, and the closing dollar cannot be followed by a digit. Prices such as `Giá $50 và $60` stay in the surrounding text. Pass SRT cue text, not timestamps or whole subtitle files.

Supported notation includes ASCII variables, selected Greek names (`alpha`, `beta`, `gamma`, `theta`, `pi`), arithmetic, factorials, comparisons, set operations, fractions, square/nth roots, exponents, subscripts, open/closed intervals, sums, and integrals. Common Unicode forms are accepted too. Adjacent factors omit “nhân”; explicit multiplication retains it. Integers and decimals use `num2vi`, including its positional number-reading rules.

`\sin`, `\cos`, `\tan`, `\log` and `\ln` read function arguments; `\log_2 x` reads a base and `\sin^2(x)` reads a function power. Use braces for a multi-digit argument, for example `x^{12}` or `\log_{12} x`. Compound arguments retain audible grouping. Integrals must end in an explicit differential, for example `\int_a^b f(x)\,dx`. Bounded sums/integrals require both bounds. LaTeX presentation spacing and `\left`/`\right` are ignored.

A comma between digits is a decimal separator: `(2,5)` reads as a grouped decimal. After `\in` or `\notin` (∈ or ∉), or next to `\cup` or `\cap` (∪ or ∩), a compact pair is an open interval, as in `x \in (0,1) \cup (2,3)`. Elsewhere, write an open interval as `(2, 5)` or `(2;5)`. Compact intervals with a square bracket, such as `[0,2]`, retain their interval reading. Use a semicolon for decimal endpoints, as in `[1,5;2,5]`.

A single dot without a decimal comma is always a decimal point: `1.000` reads as “một phẩy không không không”. With a decimal comma, dots separate groups of three digits: `1.234,5` reads like `1234,5`. Invalid grouping such as `1.23,5` raises `MathTextError`.

Each formula is limited to 4,096 characters, 2,048 tokens and 32 nesting levels. Unknown commands or malformed input return an error instead of silently dropping symbols. No automatic formula detection is added: math mode defaults to false, and the existing Vietnamese normalization heuristic remains unchanged. Strict math mode is Vietnamese-only.

## Validation

`tests/vi_math.rs` ports the formula and rejection cases from VieNeu #244, updating the implicit multiplication and number readings requested by the maintainer. It also checks functions, grouping, resource limits, batches, Unicode boundaries, and normalization parity with manually written Vietnamese. `tests/python/test_math.py` checks the Python bindings, parallel batch API and complete normalization/G2P pipeline. Run the complete Rust suite with `cargo test --release --no-default-features` and rebuild the extension before running `uv run pytest`.
