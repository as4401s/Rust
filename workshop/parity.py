"""Independent reference for the original two teaching weights."""
from pathlib import Path
import math
import subprocess


def reference(text: str) -> float | str:
    words = text.split()
    if not words:
        return "empty"
    if len(words) > 4:
        return "too long"
    return (words.count("great") - words.count("slow")) / len(words)


def check() -> None:
    result = subprocess.run(
        ["cargo", "run", "--quiet", "--example", "inference"],
        cwd=Path(__file__).parent, check=True, capture_output=True, text=True, timeout=120
    )
    rows = result.stdout.splitlines()
    reviews = ["great", "great but", "slow", "", "not great"]
    for text, line in zip(reviews, rows, strict=True):
        label, actual = line.split("\t")
        expected = reference(text)
        if isinstance(expected, str):
            matches = actual == expected
        else:
            matches = math.isclose(float(actual), expected, abs_tol=1e-6)
        if label != text or not matches:
            raise ValueError(f"{text!r} gave {line!r}, expected {expected}")
        print(repr(text), actual)


if __name__ == "__main__":
    check()
