use recursa_example_timetable::parse;

#[test]
fn trains_keep_their_time_destination_and_stops() {
    let timetable = parse("train 09:15 to Newcastle via Hornsby, Gosford; train 10:02 to Bondi;")
        .expect("timetable parses");
    let trains = timetable.trains.iter().collect::<Vec<_>>();
    assert_eq!(trains.len(), 2);
    assert_eq!(trains[0].departs.text(), "09:15");
    assert_eq!(trains[0].destination.name.text(), "Newcastle");
    let via = trains[0].via.as_ref().expect("the first train has stops");
    let stops = via.stops.iter().map(|stop| stop.name.text());
    assert_eq!(stops.collect::<Vec<_>>(), ["Hornsby", "Gosford"]);
    assert!(trains[1].via.is_none());
}

#[test]
fn incomplete_or_unknown_text_is_rejected() {
    for source in [
        "",
        "train 09:15 to Bondi",
        "train 09:15 to Bondi via;",
        "bus 1;",
    ] {
        assert!(parse(source).is_err(), "{source:?} is not a timetable");
    }
}
