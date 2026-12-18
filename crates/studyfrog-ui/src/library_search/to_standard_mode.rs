use super::*;

/// Switches the library search back to standard mode, reading the fields from the query and keeping the old values when it cannot be shown.
pub(in super::super) fn to_standard_mode(state: &mut State) {
    let parsed = parse_query(&state.library.search.query)
        .ok()
        .and_then(|q| fields_of(&q).map(|f| (f, q.order)));
    match parsed {
        Some(((word, fields), order)) => {
            state.browser.search = word;
            state.library.search = SearchState {
                query: state.library.search.query.clone(),
                ..fields
            };
            if !order.is_empty() {
                state.library.sort = order;
            }
        }
        None => {
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: "That query is more than the fields can show, so they keep their old values."
                    .to_owned(),
            });
        }
    }
    state.library.search.mode = SearchMode::Standard;
}

/// Handle a message of the bar.
pub fn update(state: &mut State, msg: SearchMsg) {
    match msg {
        SearchMsg::Mode(true) => to_query_mode(state),
        SearchMsg::Mode(false) => to_standard_mode(state),
        SearchMsg::Kind(k) => state.library.search.kind = k,
        SearchMsg::Status(v) => state.library.search.status = v,
        SearchMsg::Priority(p) => state.library.search.priority = p,
        SearchMsg::Query(text) => state.library.search.query = text,
        SearchMsg::Complete(n) => {
            let text = state.library.search.query.clone();
            if let Some(c) = complete(&text).get(n) {
                state.library.search.query = apply(&text, c);
            }
        }
    }
}
