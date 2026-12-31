use sea_g2p_rs::lang::vi::Normalizer;

#[test]
fn preserves_unary_minus_on_comma_decimals() {
    let n = Normalizer::new("vi", None);
    let cases = [
        ("-2,5", "âm hai phẩy năm"),
        ("-0,5", "âm không phẩy năm"),
        ("-2,5°C đến 3°C", "âm hai phẩy năm độ xê đến ba độ xê"),
        ("-2,5 phần trăm", "âm hai phẩy năm phần trăm"),
        ("(-2,5)", "âm hai phẩy năm"),
        ("-2,5, rồi tăng", "âm hai phẩy năm, rồi tăng"),
        ("-1.234,5", "âm một nghìn hai trăm ba mươi bốn phẩy năm"),
        ("-2,00", "âm hai"),
        ("-2,5 kg", "âm hai phẩy năm ki lô gam"),
        ("2,5 -3,5", "hai phẩy năm âm ba phẩy năm"),
        ("-2,5–3,5", "âm hai phẩy năm đến ba phẩy năm"),
    ];
    let failures: Vec<_> = cases
        .into_iter()
        .filter_map(|(input, expected)| {
            let actual = n.normalize(input, false);
            (actual != expected).then_some((input, expected, actual))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn leaves_other_number_contexts_unchanged() {
    let n = Normalizer::new("vi", None);
    for (input, expected) in [
        ("âm -2,5", "âm hai phẩy năm"),
        ("giảm -2,5%", "giảm âm hai phẩy năm phần trăm"),
        ("-10°C", "âm mười độ xê"),
        ("-2.5", "âm hai chấm năm"),
        ("-5", "âm năm"),
        ("2,5–3,5", "hai phẩy năm đến ba phẩy năm"),
        ("mã AB-2,5", "mã <en>a b</en> hai phẩy năm"),
        ("x = -2,5", "ích bằng âm hai phẩy năm"),
        ("-2,5e-3", "âm hai phẩy năm nhân mười mũ trừ ba"),
        ("-2,5,3", "hai phẩy năm phẩy ba"),
        ("2,5°C", "hai phẩy năm độ xê"),
        ("12,345 km", "mười hai nghìn ba trăm bốn mươi lăm ki lô mét"),
    ] {
        assert_eq!(n.normalize(input, false), expected, "{input:?}");
    }
}
