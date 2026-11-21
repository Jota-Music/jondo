use super::*;

fn song(id: &str, name: &str) -> Song {
    Song {
        id: id.to_owned(),
        name: name.to_owned(),
        ..Default::default()
    }
}

#[test]
fn a_filter_that_keeps_the_first_rows_still_narrows_the_list() {
    let songs = vec![
        song("spotify:track:a", "Love"),
        song("spotify:track:b", "Lovely"),
        song("spotify:track:c", "Other"),
    ];
    let table = Table::build(songs, "love", Order::Added, true);

    assert_eq!(table.rows.len(), 2);
    assert_eq!(
        table.songs.len(),
        2,
        "a play from the list queues what the list shows"
    );
}

#[test]
fn an_unfiltered_list_shares_the_full_one() {
    let songs = vec![
        song("spotify:track:a", "One"),
        song("spotify:track:b", "Two"),
    ];
    let table = Table::build(songs, "", Order::Added, true);

    assert_eq!(table.songs.len(), 2);
    assert_eq!(table.rows.len(), 2);
}
