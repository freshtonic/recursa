use recursa_example_agenda::parse;

// ANCHOR: body
fn main() -> Result<(), String> {
    let agenda = parse(
        "meeting 09:15 with Priya about Budget, Hiring;
         meeting 10:30 with Sam;",
    )?;

    for meeting in agenda.meetings.iter() {
        let topics = meeting
            .topics
            .as_ref()
            .map_or(0, |topics| topics.items.len());
        println!(
            "{} with {}, {topics} topics",
            meeting.starts.text(),
            meeting.person.text.text(),
        );
    }
    Ok(())
}
// ANCHOR_END: body
