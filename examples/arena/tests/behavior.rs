use recursa_example_arena::highest;

#[test]
fn an_arena_tree_is_read_through_its_parsed_value() {
    assert_eq!(highest("40, 60, 5").expect("parses"), Some(60));
    assert!(highest("40,").is_err());
}
