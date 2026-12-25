use recursa_example_agenda::parse;

#[test]
fn meetings_keep_their_time_person_and_topics() {
    let agenda = parse("meeting 09:15 with Priya about Budget, Hiring; meeting 10:30 with Sam;")
        .expect("agenda parses");
    let meetings = agenda.meetings.iter().collect::<Vec<_>>();
    assert_eq!(meetings.len(), 2);
    assert_eq!(meetings[0].starts.text(), "09:15");
    assert_eq!(meetings[0].person.text.text(), "Priya");
    let topics = meetings[0]
        .topics
        .as_ref()
        .expect("the first meeting has topics");
    let items = topics.items.iter().map(|item| item.text.text());
    assert_eq!(items.collect::<Vec<_>>(), ["Budget", "Hiring"]);
    assert!(meetings[1].topics.is_none());
}

#[test]
fn incomplete_or_unknown_text_is_rejected() {
    for source in [
        "",
        "meeting 09:15 with Sam",
        "meeting 09:15 with Sam about;",
        "lunch 1;",
    ] {
        assert!(parse(source).is_err(), "{source:?} is not an agenda");
    }
}
