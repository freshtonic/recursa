use recursa_example_keyword_names::grammar::{Light, lex};

#[test]
fn only_unreserved_keywords_can_be_names() {
    for (source, name, twice) in [
        ("light twice at 40", Some("twice"), false),
        ("light twice at 40 please twice", Some("twice"), true),
        ("light Hall at 40", Some("Hall"), false),
        ("light at at 40", None, false),
    ] {
        let lexed = lex(source);
        let light = Light::parse(&mut lexed.input()).map(|parsed| parsed.into_ast());
        let light = light.as_ref().ok();
        assert_eq!(light.map(|light| light.name.text.text()), name, "{source}");
        assert_eq!(light.is_some_and(|light| light.twice), twice, "{source}");
    }
}
