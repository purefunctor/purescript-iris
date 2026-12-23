import re
import sys
from fractions import Fraction
from pathlib import Path

RUNTIME = Path(__file__).resolve().parent.parent / "runtime" / "runtime.c"

SMALLEST_BINARY_EXPONENT = -1074
LARGEST_BINARY_EXPONENT = 971
LARGEST_SIGNIFICAND = 2**53 - 1
SMALLEST_NORMAL_SIGNIFICAND = 2**52
WORD = 2**64


def require(condition, message):
    if not condition:
        sys.exit(f"number printing check failed: {message}")


def constants(source, pattern):
    found = re.findall(pattern, source)
    require(len(found) == 1, f"expected one match for {pattern!r} in {RUNTIME}, found {len(found)}")
    groups = found[0] if isinstance(found[0], tuple) else (found[0],)
    return [int(group) for group in groups]


SOURCE = RUNTIME.read_text()
[FIRST_ANCHOR] = constants(SOURCE, r"#define IRIS_POWER_OF_TEN_FIRST_ANCHOR \((-?\d+)\)")
[ANCHOR_STEP] = constants(SOURCE, r"#define IRIS_POWER_OF_TEN_ANCHOR_STEP (\d+)")
LOG2_FACTOR, LOG2_SHIFT = constants(SOURCE, r"return \(exponent \* (\d+)\) >> (\d+);")
LOG10_FACTOR, LOG10_CLOSER_OFFSET, LOG10_SHIFT = constants(
    SOURCE, r"\(binary_exponent \* (\d+) - \(lower_neighbour_is_closer \? (\d+) : 0\)\) >> (\d+);"
)
[LARGEST_EXACT_REMAINDER] = constants(SOURCE, r"\(uint64_t\)\(product >> 64\) \| \(\(uint64_t\)product > (\d+)\)")

ANCHOR_ROWS = re.findall(r"^  \{0x([0-9a-f]{16}), 0x([0-9a-f]{16})\},$", SOURCE, re.MULTILINE)
ANCHORS = [int(high + low, 16) for high, low in ANCHOR_ROWS]


def floor_log2_power_of_ten(exponent):
    return (exponent * LOG2_FACTOR) >> LOG2_SHIFT


def exact_significand(exponent):
    return Fraction(10) ** exponent * Fraction(2) ** (127 - floor_log2_power_of_ten(exponent))


def runtime_significand(exponent):
    anchor, remaining = divmod(exponent - FIRST_ANCHOR, ANCHOR_STEP)
    require(0 <= anchor < len(ANCHORS), f"the table does not reach 10^{exponent}")
    require(5**remaining < WORD, f"5^{remaining} does not fit in 64 bits")

    floor_log2 = floor_log2_power_of_ten(exponent)
    shift = floor_log2 - floor_log2_power_of_ten(exponent - remaining) - remaining
    require(0 <= shift < 64, f"the shift for 10^{exponent} is {shift}")

    significand = (ANCHORS[anchor] * 5**remaining >> shift) + 1
    require(significand < 2**128, f"the significand of 10^{exponent} does not fit in 128 bits")
    return significand


def first_multiplier(factor, modulus, low, high):
    if low == 0:
        return 0
    factor %= modulus
    if factor == 0:
        return None
    multiplier = -(-low // factor)
    if factor * multiplier <= high:
        return multiplier
    wraps = first_multiplier(modulus % factor, factor, -high % factor, -low % factor)
    if wraps is None:
        return None
    return -(-(low + modulus * wraps) // factor)


def multipliers_with_remainder(factor, modulus, low, high, largest):
    previous = 0
    while low <= high:
        offset = factor * (previous + 1)
        shifted_low, shifted_high = (low - offset) % modulus, (high - offset) % modulus
        if shifted_low > shifted_high:
            distance = 0
        else:
            distance = first_multiplier(factor, modulus, shifted_low, shifted_high)
        if distance is None or previous + 1 + distance > largest:
            return
        previous += 1 + distance
        yield previous


def check_round_to_odd(multiplier, scale, significand, shift):
    exact = multiplier * scale
    expected = exact.numerator // exact.denominator | (exact.denominator != 1)
    product = (multiplier << shift) * significand >> 64
    actual = product >> 64 | (product % WORD > LARGEST_EXACT_REMAINDER)
    require(actual == expected, f"{multiplier} * {scale} rounds to {actual} instead of {expected}")


def check_binary_exponent(binary_exponent, lower_neighbour_is_closer):
    offset = LOG10_CLOSER_OFFSET if lower_neighbour_is_closer else 0
    exponent = (binary_exponent * LOG10_FACTOR - offset) >> LOG10_SHIFT
    width = Fraction(2) ** binary_exponent * (Fraction(3, 4) if lower_neighbour_is_closer else 1)
    require(
        Fraction(10) ** exponent <= width < Fraction(10) ** (exponent + 1),
        f"10^{exponent} is the wrong scale for 2^{binary_exponent}",
    )

    shift = binary_exponent + floor_log2_power_of_ten(-exponent) + 1
    largest = 4 * LARGEST_SIGNIFICAND + 2
    require(shift >= 0 and largest << shift < WORD, f"the shift for 2^{binary_exponent} is {shift}")

    significand = runtime_significand(-exponent)
    scale = Fraction(2) ** binary_exponent / Fraction(10) ** exponent
    if lower_neighbour_is_closer:
        middle = 4 * SMALLEST_NORMAL_SIGNIFICAND
        for multiplier in (middle - 1, middle, middle + 2):
            check_round_to_odd(multiplier, scale, significand, shift)
        return 0

    error = (significand - exact_significand(-exponent)) * (largest << shift) / 2**128
    require(
        0 <= error * WORD < LARGEST_EXACT_REMAINDER + 1,
        f"the error for 2^{binary_exponent} makes an exact product look inexact",
    )

    even_scale = 2 * scale
    factor, modulus = even_scale.numerator % even_scale.denominator, even_scale.denominator
    carrying = modulus - int(error * modulus)
    carries = multipliers_with_remainder(factor, modulus, carrying, modulus - 1, largest // 2)
    require(next(carries, None) is None, f"the error for 2^{binary_exponent} carries into the result")

    nearly_exact = ((LARGEST_EXACT_REMAINDER + 1) * modulus - 1) // WORD
    count = 0
    for half in multipliers_with_remainder(factor, modulus, 1, nearly_exact, largest // 2):
        check_round_to_odd(2 * half, scale, significand, shift)
        count += 1
    return count


def main():
    for exponent in range(-324, 325):
        require(
            2**127 <= exact_significand(exponent) < 2**128,
            f"the base-two logarithm of 10^{exponent} is wrong",
        )

    nearly_exact = 0
    for binary_exponent in range(SMALLEST_BINARY_EXPONENT, LARGEST_BINARY_EXPONENT + 1):
        nearly_exact += check_binary_exponent(binary_exponent, False)
        if binary_exponent > SMALLEST_BINARY_EXPONENT:
            check_binary_exponent(binary_exponent, True)

    print(f"every scaled product rounds correctly ({nearly_exact} nearly exact products checked one by one)")


if __name__ == "__main__":
    main()
