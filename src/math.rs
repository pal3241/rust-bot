use std::str::FromStr;

/// Evaluate a deliberately small, deterministic mathematical expression language.
/// No Rust, shell, network, or arbitrary code execution is exposed to expressions.
pub fn evaluate(input: &str) -> Result<String, String> {
    let expression = input.trim();
    if expression.is_empty() {
        return Err("expression is empty".into());
    }
    if expression.chars().count() > 512 {
        return Err("expression is too long (maximum 512 characters)".into());
    }
    if expression.chars().any(char::is_control) {
        return Err("control characters are not allowed".into());
    }

    let parsed = meval::Expr::from_str(expression)
        .map_err(|e| format!("invalid mathematical expression: {e}"))?;

    let mut context = meval::Context::new();
    context.var("pi", std::f64::consts::PI);
    context.var("tau", std::f64::consts::TAU);
    context.var("e", std::f64::consts::E);
    context.func("sin_deg", |x| x.to_radians().sin());
    context.func("cos_deg", |x| x.to_radians().cos());
    context.func("tan_deg", |x| x.to_radians().tan());
    context.func("sqrt", f64::sqrt);
    context.func("abs", f64::abs);
    context.func("floor", f64::floor);
    context.func("ceil", f64::ceil);
    context.func("round", f64::round);
    context.func("ln", f64::ln);
    context.func("log10", f64::log10);
    context.func("exp", f64::exp);
    context.func2("percent", |value, percentage| value * percentage / 100.0);
    context.func2("min2", f64::min);
    context.func2("max2", f64::max);
    context.func("factorial", factorial);

    let value = parsed
        .eval_with_context(context)
        .map_err(|e| format!("calculation error: {e}"))?;
    if !value.is_finite() {
        return Err("result is not a finite real number".into());
    }
    Ok(format_number(value))
}

fn factorial(value: f64) -> f64 {
    if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value > 170.0 {
        return f64::NAN;
    }
    (1..=value as u32).fold(1.0, |acc, n| acc * f64::from(n))
}

fn format_number(value: f64) -> String {
    if value == 0.0 {
        return "0".into();
    }
    if value.fract() == 0.0 && value.abs() < 1.0e15 {
        return format!("{value:.0}");
    }
    let mut output = format!("{value:.12}");
    while output.contains('.') && output.ends_with('0') {
        output.pop();
    }
    if output.ends_with('.') {
        output.pop();
    }
    output
}

#[cfg(test)]
mod tests {
    use super::evaluate;

    #[test]
    fn evaluates_arithmetic_and_precedence() {
        assert_eq!(evaluate("(125 * 48) / 6").unwrap(), "1000");
        assert_eq!(evaluate("2 + 3 * 4").unwrap(), "14");
        assert_eq!(evaluate("2^10").unwrap(), "1024");
        assert_eq!(evaluate("10 % 3").unwrap(), "1");
        assert_eq!(evaluate("min2(8, 3)").unwrap(), "3");
        assert_eq!(evaluate("max2(8, 3)").unwrap(), "8");
    }

    #[test]
    fn evaluates_math_functions_and_constants() {
        assert_eq!(evaluate("sqrt(144)").unwrap(), "12");
        assert_eq!(evaluate("factorial(5)").unwrap(), "120");
        assert_eq!(evaluate("percent(250, 15)").unwrap(), "37.5");
        assert_eq!(evaluate("sin_deg(30)").unwrap(), "0.5");
        assert_eq!(evaluate("sin(pi / 2)").unwrap(), "1");
        assert_eq!(evaluate("pi").unwrap(), format!("{:.12}", std::f64::consts::PI).trim_end_matches('0').trim_end_matches('.'));
    }

    #[test]
    fn rejects_invalid_and_unsafe_inputs() {
        assert!(evaluate("").is_err());
        assert!(evaluate("1 / 0").is_err());
        assert!(evaluate("factorial(-1)").is_err());
        assert!(evaluate("x + 1").is_err());
        assert!(evaluate(&"1".repeat(513)).is_err());
        assert!(evaluate("sqrt(-1)").is_err());
    }
}
