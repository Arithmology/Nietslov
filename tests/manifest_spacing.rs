use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};

#[test]
fn equivalent_wrapping_retains_the_original_source() {
    let text = "For permutations X,Y of 3 letters. How many ordered pairs satisfy XY⁻¹=identity?";
    let one = Manifest::Statement {
        version: 1,
        statement: text.into(),
    };
    let wrapped = Manifest::parse(&format!(
        "version: 1\nstatement: |-\n  {}",
        text.replace(' ', "\n  ")
    ))
    .unwrap();
    let result = wrapped.discover(DEFAULT_BUDGET).unwrap();
    let cert = result.certificate().unwrap();
    assert_eq!(one.compile().unwrap(), result.compiled);
    assert!(cert.verify_against(&wrapped, None).unwrap());
    assert!(!cert.verify_against(&one, None).unwrap());
    assert!(wrapped.discover(0).unwrap().certificate().is_none());
    for statement in [
        format!("{}{}", " ".repeat(4096), text),
        format!("{text} Except fixed points."),
    ] {
        assert_eq!(
            Manifest::Statement {
                version: 1,
                statement: statement.clone()
            }
            .compile()
            .unwrap(),
            statement
        );
    }
}
