"""Time the Vietnamese reader and the default normalization path.

Run with the sea-g2p Python bindings installed:
    python scripts/benchmark_vi_math.py

For comparison with the Python prototype, run the same command in an
environment with sea-g2p 0.11.0 and VieNeu-TTS PR 244's src on PYTHONPATH,
adding --python-reader. Only the ordinary text case uses the full normalizer.
"""

import argparse
from time import perf_counter_ns

import sea_g2p


def measure(label, read, inputs, count):
    expected = [read(text) for text in inputs]
    for i in range(150):
        read(inputs[i % len(inputs)])

    times = []
    for i in range(count):
        text = inputs[i % len(inputs)]
        start = perf_counter_ns()
        result = read(text)
        times.append(perf_counter_ns() - start)
        if result != expected[i % len(inputs)]:
            raise ValueError(f"Inconsistent result for {text!r}")

    times.sort()
    rate = count * 1e9 / sum(times)
    p50, p95, p99 = (times[count * p // 100 - 1] / 1000 for p in (50, 95, 99))
    print(f"{label:12} {count:7} {rate:10,.0f} {p50:9.2f} {p95:9.2f} {p99:9.2f}")


def benchmark(reader):
    def reject(text):
        try:
            reader.normalize_math_text(text)
        except reader.MathTextError:
            return
        raise ValueError(f"Accepted invalid input {text!r}")

    simple = ["x+y", "x^2", r"A \cap B", "a-b", "a=b"]
    nested = [
        r"\frac{a+b}{c} \ge \sqrt{x}",
        r"\frac{1}{\frac{a}{b}}",
        r"\sqrt{a^{b+c}}",
    ]
    sentences = [
        f"Trong bài toán này, ta có <math>{expr}</math>." for expr in simple + nested
    ]
    invalid = [r"$\foo{x}$", "$x+$", "<math>x"]
    ordinary = ["Hôm nay trời đẹp.", "Tôi có 12 cuốn sách.", "Chúng ta cùng học toán."]

    print("Workload       Calls    Calls/s    p50 µs    p95 µs    p99 µs")
    measure("Simple", reader.verbalize_math, simple, 10_000)
    measure("Nested", reader.verbalize_math, nested, 10_000)
    measure("Sentences", reader.normalize_math_text, sentences, 10_000)
    measure("Documents", reader.normalize_math_text, [" ".join(sentences * 8)], 1_000)
    measure("Invalid", reject, invalid, 10_000)
    measure("Ordinary", sea_g2p.Normalizer("vi").normalize, ordinary, 100_000)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--python-reader", action="store_true", help="Use VieNeu's Python prototype"
    )
    if parser.parse_args().python_reader:
        from vieneu_utils import math_text

        benchmark(math_text)
    else:
        benchmark(sea_g2p)
