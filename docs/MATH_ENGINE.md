# Math Engine

Sena's `math` tool evaluates numeric expressions with a deterministic parser. The LLM selects the tool and supplies an expression; Rust evaluates it and returns the result. The model must not invent a numeric result when evaluation is available.

## Tool contract

Tool name: `math`

Input:

```json
{ "expression": "(125 * 48) / 6" }
```

Output is a formatted numeric string, or a bounded error message.

## Supported syntax

- Arithmetic: `+`, `-`, `*`, `/`, `%`
- Parentheses and powers: `(2 + 3)^4`
- Constants: `pi`, `e`, `tau`
- Standard numeric/trigonometric functions supplied by meval, including `sin`, `cos`, `tan`, `sqrt`, `abs`, `ln`, `log10`, `exp`, `floor`, `ceil`, and `round`
- Degree helpers: `sin_deg`, `cos_deg`, `tan_deg`
- Custom helpers: `percent(value, percentage)`, `factorial(n)`, `min2(a, b)`, `max2(a, b)`

Standard trigonometric functions use radians. The `*_deg` functions use degrees. `percent(250, 15)` means 15 percent of 250 and returns 37.5.

## Safety and numerical behavior

- Maximum input length: 512 Unicode scalar values.
- Empty input and control characters are rejected.
- Only parser-supported mathematical expressions are evaluated; no shell, Rust, file, network, or arbitrary code execution is exposed.
- NaN and infinite results are rejected.
- Factorial accepts integers from 0 through 170.
- Results are formatted to at most 12 fractional decimal places; trailing zeroes are removed. This is floating-point numeric computation, not arbitrary-precision decimal arithmetic. Do not use it for financial ledgers or exact decimal accounting.
- Division by zero and invalid domains return an error instead of a fabricated value.

## Examples

| Expression | Result |
|---|---:|
| `(125 * 48) / 6` | `1000` |
| `2^10` | `1024` |
| `sqrt(144)` | `12` |
| `percent(250, 15)` | `37.5` |
| `sin_deg(30)` | `0.5` |
| `factorial(5)` | `120` |

## Complex numbers

The `complex_solve` tool currently supports complex square roots. It accepts `operation="square_root"` plus numeric `real` and `imaginary` components for `z = real + imaginary*i`. It returns both roots, their components, and a verification flag. For example, `real=-5` and `imaginary=-12` returns `2 - 3i` and `-2 + 3i`. The implementation uses `num-complex` and verifies both candidates by squaring them.

## Future extensions

Statistics, unit conversion, equation solving, symbolic algebra, calculus, and matrix operations are separate planned capabilities. They must not be advertised as supported by the current `math` tool until implemented and tested.
