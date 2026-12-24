use recursa_example_timetable::parse;

// ANCHOR: body
fn main() -> Result<(), String> {
    let timetable = parse(
        "train 09:15 to Newcastle via Hornsby, Gosford;
         train 10:02 to Bondi;",
    )?;

    for train in timetable.trains.iter() {
        let stops = train.via.as_ref().map_or(0, |via| via.stops.iter().count());
        println!(
            "{} to {}, {stops} stops on the way",
            train.departs.text(),
            train.destination.name.text(),
        );
    }
    Ok(())
}
// ANCHOR_END: body
