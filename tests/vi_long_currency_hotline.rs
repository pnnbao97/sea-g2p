use sea_g2p_rs::lang::vi::Normalizer;

#[test]
fn reads_ungrouped_long_currency_as_cardinal_and_hyphenated_hotline_by_digit() {
    let n = Normalizer::new("vi", None);
    assert_eq!(
        n.normalize("150000000000 đồng", false),
        "một trăm năm mươi tỷ đồng"
    );
    assert_eq!(
        n.normalize("100000000000 đồng", false),
        "một trăm tỷ đồng"
    );
    assert_eq!(
        n.normalize("tổng đài 1900-1234", false),
        "tổng đài một chín không không một hai ba bốn"
    );
    assert_eq!(
        n.normalize("Hotline 1800–6601", false),
        "hotline một tám không không sáu sáu không một"
    );
    // Bare long account/ID numbers stay digit-by-digit.
    assert_eq!(
        n.normalize("50000000000", false),
        "năm không không không không không không không không không không"
    );
}
