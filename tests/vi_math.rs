use sea_g2p_rs::lang::vi::{
    math::{normalize_math_text, verbalize_math},
    num2vi::n2w,
    Normalizer,
};
#[test]
fn original_formula_spec() {
    let cases = [
        ("A \\cap B", "a giao bê"),
        ("A∩B", "a giao bê"),
        ("A \\cup B", "a hợp bê"),
        ("[0,2]", "đoạn từ không đến hai"),
        ("(0, 2)", "khoảng từ không đến hai"),
        ("[0,2)", "nửa khoảng từ không đến hai, đóng bên trái"),
        ("(0,2]", "nửa khoảng từ không đến hai, đóng bên phải"),
        ("x∈[0,2]", "ích thuộc đoạn từ không đến hai"),
        (
            "\\frac{a+b}{c}",
            "phân số, tử là a cộng bê, mẫu là xê, hết phân số",
        ),
        ("x^2", "ích bình phương"),
        ("x²", "ích bình phương"),
        ("x³", "ích lập phương"),
        ("y_1", "i dài chỉ số một"),
        ("x^{a+b}", "ích mũ mở ngoặc a cộng bê đóng ngoặc"),
        ("x_{i+1}", "ích chỉ số mở ngoặc i cộng một đóng ngoặc"),
        ("\\sqrt{x}", "căn bậc hai của ích, hết căn"),
        ("\\sqrt[3]{ABC}", "căn bậc ba của a bê xê, hết căn"),
        ("∛ABC", "căn bậc ba của a bê xê, hết căn"),
        ("√x", "căn bậc hai của ích, hết căn"),
        (
            "\\sum_{i=1}^{n} a_i",
            "tổng từ i bằng một đến nờ của a chỉ số i, hết tổng",
        ),
        (
            "\\int_a^b f(x)\\,dx",
            "tích phân từ a đến bê của ép của mở ngoặc ích đóng ngoặc theo ích, hết tích phân",
        ),
        ("-2≤x", "âm hai nhỏ hơn hoặc bằng ích"),
        ("a \\times b \\ne c", "a nhân bê khác xê"),
        ("1.50", "một phẩy năm không"),
        ("\\left[0,2\\right]", "đoạn từ không đến hai"),
        ("\\alpha+\\beta≈π", "an pha cộng bê ta xấp xỉ bằng pi"),
        ("12.50+1", "mười hai phẩy năm không cộng một"),
        ("√12.50", "căn bậc hai của mười hai phẩy năm không, hết căn"),
        ("A\u{00a0}∩\u{2003}B", "a giao bê"),
    ];
    for (formula, expected) in cases {
        assert_eq!(verbalize_math(formula).unwrap(), expected, "{formula}");
    }
}
#[test]
fn malformed_formulas_fail() {
    let cases = [
        "",
        " ",
        "x+",
        "{x",
        "x}",
        "[0,2",
        "()",
        "\\frac{x}",
        "\\sqrt{}",
        "\\unknown{x}",
        "\\input{file}",
        "\\begin{matrix}a\\end{matrix}",
        "x^^2",
        "x_1_2",
        "\\sum_{i=1}a_i",
        "\\int_a^b f(x)",
        "x^12",
        "√",
        "(1,2,3)",
        "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
        "{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{x}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}}",
        "\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrt\\sqrtx",
        "١٢",
        "１２",
        "√١٢",
    ];
    for formula in cases {
        assert!(verbalize_math(formula).is_err(), "{formula}");
    }
}

#[test]
fn requested_implicit_products_and_functions() {
    let cases = [
        ("2x", "hai ích"),
        ("12x", "mười hai ích"),
        ("ab", "a bê"),
        (r"2\times x", "hai nhân ích"),
        (r"a\cdot b", "a nhân bê"),
        (r"\sin x", "sin của ích"),
        (r"\cos(x)", "cô sin của mở ngoặc ích đóng ngoặc"),
        (r"\tan{x}", "tang của ích"),
        (r"\log x", "lô ga rít của ích"),
        (r"\ln x", "lô ga rít tự nhiên của ích"),
        (r"\log_{12} x", "lô ga rít cơ số mười hai của ích"),
        (
            r"\sin^2(x)",
            "mở ngoặc sin của mở ngoặc ích đóng ngoặc đóng ngoặc bình phương",
        ),
        (
            r"\int_a^b \sin(x)\,dx",
            "tích phân từ a đến bê của sin của mở ngoặc ích đóng ngoặc theo ích, hết tích phân",
        ),
    ];
    for (formula, expected) in cases {
        assert_eq!(verbalize_math(formula).unwrap(), expected, "{formula}");
    }
    for formula in [r"\sin", r"\cos{}", r"\tan(x", r"\log_2", r"\ln\unknown{x}"] {
        assert!(verbalize_math(formula).is_err(), "{formula}");
    }
}

#[test]
fn numbers_share_the_existing_vietnamese_reader() {
    for digits in ["12", "15", "21", "25", "101", "1250", "1000000", "01", "0"] {
        assert_eq!(
            verbalize_math(&format!("{digits}x")).unwrap(),
            format!("{} ích", n2w(digits))
        );
    }
    assert_eq!(verbalize_math("12.15").unwrap(), "mười hai phẩy một lăm");
}

#[test]
fn nested_scopes_are_audible() {
    assert_eq!(
        verbalize_math(r"\frac{1}{\frac{a}{b}}").unwrap(),
        "phân số, tử là một, mẫu là phân số, tử là a, mẫu là bê, hết phân số, hết phân số"
    );
    assert_eq!(verbalize_math(r"\frac{a+b}{c} \ge \sqrt{x}").unwrap(),
        "phân số, tử là a cộng bê, mẫu là xê, hết phân số lớn hơn hoặc bằng căn bậc hai của ích, hết căn");
}

#[test]
fn marked_spans_preserve_prose_and_emotions() {
    for (open, close) in [
        ("<math>", "</math>"),
        ("$", "$"),
        ("$$", "$$"),
        (r"\(", r"\)"),
        (r"\[", r"\]"),
    ] {
        assert_eq!(
            normalize_math_text(&format!("[cười] Ta có {open}12x{close}.")).unwrap(),
            "[cười] Ta có  mười hai ích ."
        );
    }
    assert_eq!(
        normalize_math_text("$x$ rồi <math>ab</math>").unwrap(),
        " ích  rồi  a bê "
    );
    for text in [
        "",
        "Chào bạn. [cười]",
        "Giá 50.000đ/cp.",
        "x^2 + y_1",
        r"Giá \$5.",
    ] {
        assert_eq!(normalize_math_text(text).unwrap(), text);
    }
    for text in [
        "Ta có $x^2",
        "<math>x</math><math>y",
        r"\(x",
        r"\[x",
        r"$x^2$ rồi $\unknown{x}$",
    ] {
        assert!(normalize_math_text(text).is_err(), "{text}");
    }
}

#[test]
fn strict_reading_precedes_markdown_and_ordinary_normalization() {
    let n = Normalizer::new("vi", None);
    for formula in ["12x", "ab", r"\frac{12}{21}", r"\sin(x)", r"\log_2 x"] {
        let spoken = verbalize_math(formula).unwrap();
        let marked = format!("Trong bài toán này, ta có ${formula}$.");
        assert_eq!(
            n.normalize_with_math(&marked, true).unwrap(),
            n.normalize(&format!("Trong bài toán này, ta có {spoken}."), true)
        );
    }
    assert!(Normalizer::new("th", None)
        .normalize_with_math("$x$", false)
        .is_err());
}

#[test]
fn adversarial_input_returns_errors_without_panicking() {
    for text in [
        "-".repeat(500),
        r"\sin ".repeat(500),
        "x ".repeat(2050),
        "🦀+x".into(),
        "x^{12}".repeat(1000),
    ] {
        assert!(verbalize_math(&text).is_err());
    }
    // Systematic malformed combinations exercise delimiter/Unicode boundaries.
    let alphabet = [
        "x", "{", "}", "(", ")", "[", "]", "^", "_", "\\", "∩", "🦀", "1", "+",
    ];
    for a in alphabet {
        for b in alphabet {
            for c in alphabet {
                let _ = verbalize_math(&format!("{a}{b}{c}"));
                let _ = normalize_math_text(&format!("Tiếng Việt ${a}{b}{c}$"));
            }
        }
    }
}

#[test]
fn function_arguments_retain_grouping() {
    assert_eq!(
        verbalize_math(r"\sin{x+y}").unwrap(),
        "sin của mở ngoặc ích cộng i dài đóng ngoặc"
    );
    assert_eq!(
        verbalize_math(r"\cos{\frac{a}{b}}").unwrap(),
        "cô sin của mở ngoặc phân số, tử là a, mẫu là bê, hết phân số đóng ngoặc"
    );
}

#[test]
fn rust_batch_preserves_order_and_rejects_later_errors() {
    let n = Normalizer::new("vi", None);
    let inputs = vec!["Ta có $12x$.".into(), "".into(), "Ta có $ab$.".into()];
    let controls = vec![
        "Ta có mười hai ích.".into(),
        "".into(),
        "Ta có a bê.".into(),
    ];
    assert_eq!(
        n.normalize_all_with_math(inputs, true).unwrap(),
        n.normalize_all(controls, true)
    );
    assert!(n
        .normalize_all_with_math(vec!["$x$".into(), "$x+$".into()], false)
        .is_err());
    assert!(Normalizer::new("id", None)
        .normalize_all_with_math(vec![], false)
        .is_err());
}

#[test]
fn function_argument_power_differs_from_function_power() {
    assert_eq!(
        verbalize_math(r"\sin x^2").unwrap(),
        "sin của mở ngoặc ích bình phương đóng ngoặc"
    );
    assert_eq!(
        verbalize_math(r"\sin{x^2}").unwrap(),
        "sin của mở ngoặc ích bình phương đóng ngoặc"
    );
    assert_eq!(
        verbalize_math(r"\sin^2 x").unwrap(),
        "mở ngoặc sin của ích đóng ngoặc bình phương"
    );
}

#[test]
fn decimal_commas_and_interval_boundaries() {
    for (formula, expected) in [
        ("x = 2,5", "ích bằng hai phẩy năm"),
        ("(2,5)", "mở ngoặc hai phẩy năm đóng ngoặc"),
        ("(2, 5)", "khoảng từ hai đến năm"),
        ("(2;5)", "khoảng từ hai đến năm"),
        ("[1,5;2,5]", "đoạn từ một phẩy năm đến hai phẩy năm"),
        ("√2,5", "căn bậc hai của hai phẩy năm, hết căn"),
    ] {
        assert_eq!(verbalize_math(formula).unwrap(), expected, "{formula}");
    }
}

#[test]
fn currency_and_formulas_can_share_a_sentence() {
    for text in ["Giá $50", "Giá $50 và $60", "Giá $ 50", r"Giá \$50"] {
        assert_eq!(normalize_math_text(text).unwrap(), text);
    }
    assert_eq!(
        normalize_math_text("Giá $50 và $x = 2,5$ hoặc $60").unwrap(),
        "Giá $50 và  ích bằng hai phẩy năm  hoặc $60"
    );
    assert_eq!(
        normalize_math_text("$2x$ và $50").unwrap(),
        " hai ích  và $50"
    );
    assert!(normalize_math_text("Giá $50 và $x+$").is_err());
    assert!(normalize_math_text("$$50").is_err());
}

#[test]
fn factorials_and_variable_names() {
    assert_eq!(
        normalize_math_text("<math>n!</math>").unwrap().trim(),
        "nờ giai thừa"
    );
    assert_eq!(verbalize_math("5!").unwrap(), "năm giai thừa");
    assert_eq!(
        verbalize_math("(n+1)!").unwrap(),
        "mở ngoặc nờ cộng một đóng ngoặc giai thừa"
    );
    assert_eq!(verbalize_math("r").unwrap(), "rờ");
    assert!(verbalize_math("!").is_err());
}

#[test]
fn membership_disambiguates_compact_open_intervals() {
    for (formula, expected) in [
        (r"x \in (0,1)", "ích thuộc khoảng từ không đến một"),
        (r"x \notin (0,1)", "ích không thuộc khoảng từ không đến một"),
        (
            r"x \in \left(0,1\right)",
            "ích thuộc khoảng từ không đến một",
        ),
        ("x∈(-1,2)", "ích thuộc khoảng từ âm một đến hai"),
        ("x∉(0,1)", "ích không thuộc khoảng từ không đến một"),
        (
            "x∈(1,5;2,5)",
            "ích thuộc khoảng từ một phẩy năm đến hai phẩy năm",
        ),
        ("(2,5)", "mở ngoặc hai phẩy năm đóng ngoặc"),
    ] {
        assert_eq!(verbalize_math(formula).unwrap(), expected, "{formula}");
    }
}

#[test]
fn vietnamese_grouping_requires_a_decimal_comma() {
    for (grouped, plain) in [
        ("1.234,5", "1234,5"),
        ("12.345.678,09", "12345678,09"),
        ("√1.234,5", "√1234,5"),
        ("[1.000,5;2.000,5]", "[1000,5;2000,5]"),
    ] {
        assert_eq!(
            verbalize_math(grouped).unwrap(),
            verbalize_math(plain).unwrap(),
            "{grouped}"
        );
    }
    assert_eq!(
        verbalize_math("1.000").unwrap(),
        "một phẩy không không không"
    );
    for bad in ["1.23,5", "1234.567,8", "1.234.56,7"] {
        assert!(verbalize_math(bad).is_err(), "{bad}");
    }
}
