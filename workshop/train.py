from pathlib import Path

weights = {"great": 0, "slow": 0}
for _ in range(2):
    for word, target in [("great", 1), ("slow", -1)]:
        if weights[word] * target <= 0:
            weights[word] += target
out = Path(__file__).parent / "src" / "weights.rs"
out.write_text("".join(f"const {word.upper()}: i32 = {value};\n" for word, value in weights.items()))
print(out.name, weights)
