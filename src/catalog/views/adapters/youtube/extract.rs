use serde_json::Value;

/// The sections a search or library answer nests its renderers in. The search
/// layout wraps the list in a two-column renderer one level above the channel
/// and library layout.
pub(super) fn sections(value: &Value) -> &[Value] {
    value
        .pointer("/contents/sectionListRenderer/contents")
        .or_else(|| {
            value.pointer(
                "/contents/twoColumnSearchResultsRenderer/primaryContents/sectionListRenderer/contents",
            )
        })
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
}

/// The items one section holds, whichever renderer kind they are.
pub(super) fn items(section: &Value) -> &[Value] {
    section
        .pointer("/itemSectionRenderer/contents")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
}
