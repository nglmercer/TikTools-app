use super::*;
use tiktools_tiktok::events::{EventMetadata, EventUser, GiftEvent};
#[test]
fn cumulative_progress_final_and_missing_groups() {
    let totals = LiveTotals::default();
    let mut event = NativeLiveEvent {
        base: CanonicalLiveEvent::Gift(GiftEvent {
            user: EventUser {
                id: 1,
                ..Default::default()
            },
            gift_id: 1,
            group_id: 2,
            repeat_count: 1,
            diamond_count: 2,
            ..Default::default()
        }),
        metadata: EventMetadata {
            method: "gift".into(),
            msg_id: 0,
            is_history: false,
        },
        gift: None,
    };
    assert_eq!(totals.observe(&event, None)["increment"], 1);
    if let CanonicalLiveEvent::Gift(g) = &mut event.base {
        g.repeat_count = 3;
    }
    assert_eq!(totals.observe(&event, None)["increment"], 2);
    if let CanonicalLiveEvent::Gift(g) = &mut event.base {
        g.repeat_end = true;
    }
    assert_eq!(totals.observe(&event, None)["increment"], 0);
    if let CanonicalLiveEvent::Gift(g) = &mut event.base {
        g.group_id = 0;
    }
    assert_eq!(totals.observe(&event, None)["increment"], 3);
    assert_eq!(totals.observe(&event, None)["increment"], 3);
    // An old incomplete combo can expire; observed units were already
    // accounted before expiry and no synthetic gift must be published.
    let mut state = recover_mutex(&totals.0, "test totals");
    for (_, _, touched) in state.combos.values_mut() {
        *touched = Instant::now() - RETENTION;
    }
    drop(state);
    if let CanonicalLiveEvent::Gift(g) = &mut event.base {
        g.group_id = 3;
    }
    assert_eq!(totals.observe(&event, None)["increment"], 3);
    assert_eq!(totals.diagnostics()["combos"], 1);
}
