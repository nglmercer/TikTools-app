use super::*;
use tiktools_tiktok::events::{EventMetadata, EventUser, LikeEvent};
#[test]
fn like_batches_contribute_packet_count_not_room_cumulative_total() {
    let totals = LiveTotals::default();
    let mut event = NativeLiveEvent {
        base: CanonicalLiveEvent::Like(LikeEvent {
            user: EventUser {
                id: 11,
                ..Default::default()
            },
            count: 15,
            total: 1000,
        }),
        metadata: EventMetadata {
            method: "WebcastLikeMessage".into(),
            msg_id: 101,
            is_history: false,
        },
        gift: None,
    };
    let first = totals.observe(&event, None);
    assert_eq!(first["global"], json!({"previous": 0, "total": 15}));
    assert_eq!(first["user"], json!({"previous": 0, "total": 15}));
    if let CanonicalLiveEvent::Like(like) = &mut event.base {
        like.user.id = 12;
        like.total = 1015;
        like.count = 15;
    }
    let second = totals.observe(&event, None);
    assert_eq!(second["global"], json!({"previous": 15, "total": 30}));
    assert_eq!(second["user"], json!({"previous": 0, "total": 15}));
}

#[test]
fn likes_ingress_loss_is_sticky_scoped_and_bounded() {
    let totals = LiveTotals::default();
    let room = LiveContext {
        unique_id: "creator".into(),
        room_id: "a".into(),
        connection_id: "session".into(),
        creator_verified: true,
    };
    let other = LiveContext {
        room_id: "b".into(),
        ..room.clone()
    };
    totals.mark_like_ingress_loss(Some(&room));
    assert_eq!(totals.like_integrity_status(&room), "degraded");
    assert_eq!(totals.like_integrity_status(&other), "unknown");
    let revision = totals.like_revision();
    totals.mark_like_ingress_loss(Some(&room));
    assert_eq!(totals.like_revision(), revision);
    totals.mark_like_ingress_loss(None);
    assert_eq!(totals.like_integrity_status(&other), "degraded");
}

#[test]
fn like_projection_reports_overflow_and_preserves_existing_scores() {
    let totals = LiveTotals::default();
    let context = LiveContext {
        unique_id: "creator".into(),
        room_id: "room".into(),
        connection_id: "session".into(),
        creator_verified: true,
    };
    let mut event = NativeLiveEvent {
        base: CanonicalLiveEvent::Like(LikeEvent {
            user: EventUser {
                id: 1,
                ..Default::default()
            },
            count: u64::MAX,
            total: 0,
        }),
        metadata: EventMetadata {
            method: "like".into(),
            msg_id: 1,
            is_history: false,
        },
        gift: None,
    };
    assert_eq!(
        totals.observe(&event, Some(&context))["user"]["total"],
        u64::MAX
    );
    if let CanonicalLiveEvent::Like(like) = &mut event.base {
        like.count = 1;
    }
    let rejected = totals.observe(&event, Some(&context));
    assert!(rejected["user"].is_null());
    assert!(rejected["global"].is_null());
    assert_eq!(totals.like_leaderboard(&context)[0]["score"], u64::MAX);
    assert_eq!(totals.diagnostics()["untrackedLikeScopes"], 2);
    assert_eq!(totals.diagnostics()["likeOverflow"], 2);
    assert_eq!(totals.like_integrity_status(&context), "degraded");
    let other = LiveContext {
        unique_id: "creator".into(),
        room_id: "other".into(),
        connection_id: "session".into(),
        creator_verified: true,
    };
    assert_eq!(totals.like_integrity_status(&other), "unknown");
    assert!(totals.like_revision() > 1);
}

#[test]
fn like_projection_bounds_new_users_without_dropping_existing_users() {
    let totals = LiveTotals::default();
    let context = LiveContext {
        unique_id: "creator".into(),
        room_id: "room".into(),
        connection_id: "session".into(),
        creator_verified: true,
    };
    let mut event = NativeLiveEvent {
        base: CanonicalLiveEvent::Like(LikeEvent {
            user: EventUser {
                id: 1,
                ..Default::default()
            },
            count: 1,
            total: 0,
        }),
        metadata: EventMetadata {
            method: "like".into(),
            msg_id: 1,
            is_history: false,
        },
        gift: None,
    };
    for id in 1..CAPACITY as u64 {
        if let CanonicalLiveEvent::Like(like) = &mut event.base {
            like.user.id = id;
        }
        totals.observe(&event, Some(&context));
    }
    if let CanonicalLiveEvent::Like(like) = &mut event.base {
        like.user.id = CAPACITY as u64;
    }
    assert!(totals.observe(&event, Some(&context))["user"].is_null());
    if let CanonicalLiveEvent::Like(like) = &mut event.base {
        like.user.id = 1;
    }
    assert_eq!(totals.observe(&event, Some(&context))["user"]["total"], 2);
    assert_eq!(totals.diagnostics()["likeScopes"], CAPACITY);
    assert_eq!(totals.diagnostics()["untrackedLikeScopes"], 1);
    assert_eq!(totals.like_integrity_status(&context), "degraded");
    let unseen = LiveContext {
        unique_id: "creator".into(),
        room_id: "unseen".into(),
        connection_id: "session".into(),
        creator_verified: true,
    };
    totals.observe(&event, Some(&unseen));
    assert_eq!(totals.like_integrity_status(&unseen), "degraded");
    assert!(recover_mutex(&totals.0, "test").like_degraded_scopes.len() <= CAPACITY);
}

#[test]
fn like_leaderboard_ranks_only_observed_packet_deltas_per_room() {
    let totals = LiveTotals::default();
    let room_a = LiveContext {
        unique_id: "creator".into(),
        room_id: "room-a".into(),
        connection_id: "session-a".into(),
        creator_verified: true,
    };
    let room_b = LiveContext {
        unique_id: "creator".into(),
        room_id: "room-b".into(),
        connection_id: "session-b".into(),
        creator_verified: true,
    };
    let mut event = NativeLiveEvent {
        base: CanonicalLiveEvent::Like(LikeEvent {
            user: EventUser {
                id: 1,
                unique_id: "alice".into(),
                nickname: "Alice".into(),
                ..Default::default()
            },
            count: 15,
            total: 50_000,
        }),
        metadata: EventMetadata {
            method: "WebcastLikeMessage".into(),
            msg_id: 41,
            is_history: false,
        },
        gift: None,
    };
    totals.observe(&event, Some(&room_a));
    if let CanonicalLiveEvent::Like(like) = &mut event.base {
        like.count = 10;
        like.total = 60_000;
        like.user.id = 2;
        like.user.unique_id = "bob".into();
        like.user.nickname = "Bob".into();
    }
    totals.observe(&event, Some(&room_a));
    if let CanonicalLiveEvent::Like(like) = &mut event.base {
        like.count = 20;
        like.user.id = 2;
    }
    totals.observe(&event, Some(&room_a));

    let leaders = totals.like_leaderboard(&room_a);
    assert_eq!(leaders.len(), 2);
    assert_eq!(leaders[0]["rank"], 1);
    assert_eq!(leaders[0]["uniqueId"], "bob");
    assert_eq!(leaders[0]["score"], 30);
    assert_eq!(leaders[1]["rank"], 2);
    assert_eq!(leaders[1]["uniqueId"], "alice");
    assert_eq!(leaders[1]["score"], 15);
    assert!(totals.like_leaderboard(&room_b).is_empty());

    // Same viewer can independently rank within another room.
    totals.observe(&event, Some(&room_b));
    let other = totals.like_leaderboard(&room_b);
    assert_eq!(other.len(), 1);
    assert_eq!(other[0]["score"], 20);

    // A missing stable identity must never enter the ranked leaderboard.
    if let CanonicalLiveEvent::Like(like) = &mut event.base {
        like.user.id = 0;
        like.user.unique_id.clear();
        like.count = 9;
    }
    totals.observe(&event, Some(&room_a));
    assert_eq!(totals.like_leaderboard(&room_a).len(), 2);
}

#[test]
fn wider_like_projection_is_bounded_and_preserves_legacy_top_ten() {
    let totals = LiveTotals::default();
    let context = LiveContext {
        unique_id: "creator".into(),
        room_id: "room".into(),
        connection_id: "session".into(),
        creator_verified: true,
    };
    for id in 1..=600 {
        let event = NativeLiveEvent {
            base: CanonicalLiveEvent::Like(LikeEvent {
                user: EventUser {
                    id,
                    unique_id: format!("u{id}"),
                    nickname: format!("User {id}"),
                    ..Default::default()
                },
                count: id,
                total: 1_000_000,
            }),
            metadata: EventMetadata {
                method: "like".into(),
                msg_id: id,
                is_history: false,
            },
            gift: None,
        };
        totals.observe(&event, Some(&context));
    }
    let (_, wider) = totals.like_leaderboard_with_limit(&context, 9999);
    let top = totals.like_leaderboard(&context);
    assert_eq!(wider.len(), 500);
    assert_eq!(top, wider[..10]);
    assert_eq!(wider[0]["userId"], "600");
    assert_eq!(wider[499]["userId"], "101");
    let update = NativeLiveEvent {
        base: CanonicalLiveEvent::Like(LikeEvent {
            user: EventUser {
                id: 1,
                unique_id: "u1".into(),
                nickname: "Updated".into(),
                ..Default::default()
            },
            count: 1000,
            total: 1_001_000,
        }),
        metadata: EventMetadata {
            method: "like".into(),
            msg_id: 1001,
            is_history: false,
        },
        gift: None,
    };
    totals.observe(&update, Some(&context));
    let (_, updated) = totals.like_leaderboard_with_limit(&context, 500);
    assert_eq!(updated[0]["userId"], "1");
    assert_eq!(updated[0]["score"], 1001);
    assert_eq!(updated[0]["nickname"], "Updated");
    assert_eq!(
        updated
            .iter()
            .filter(|entry| entry["userId"] == "1")
            .count(),
        1
    );
}

#[test]
fn observed_like_ranking_matches_generic_engine_for_scores_ties_and_rooms() {
    use tiktools_aggregation::{
        engine::Engine,
        model::{Contribution, Definition, SourceRule},
    };
    let totals = LiveTotals::default();
    let mut engine = Engine::default();
    let rooms = ["room-a", "room-b"];
    for room in rooms {
        engine
            .create(Definition {
                schema_version: 1,
                id: room.into(),
                creator_id: "creator".into(),
                room_id: room.into(),
                group_by: Default::default(),
                window: Default::default(),
                user_limits: None,
                capacity: 100,
                limit: 10,
                sources: vec![SourceRule {
                    source: "tiktok.like".into(),
                    metric: "like.count".into(),
                    weight: 1,
                    enabled: true,
                    gift_multipliers: Default::default(),
                }],
            })
            .unwrap();
    }
    // Insert in reverse order so tied boundary candidates must be replaced
    // by the stable identity order, not arrival order.
    for (index, id) in (1..=14).rev().enumerate() {
        let room = rooms[index % 2];
        let context = LiveContext {
            unique_id: "creator".into(),
            room_id: room.into(),
            connection_id: "session".into(),
            creator_verified: true,
        };
        let key = id.to_string();
        let event = NativeLiveEvent {
            base: CanonicalLiveEvent::Like(LikeEvent {
                user: EventUser {
                    id,
                    unique_id: format!("viewer{id}"),
                    nickname: format!("Viewer {id}"),
                    ..Default::default()
                },
                count: 10,
                total: 100_000,
            }),
            metadata: EventMetadata {
                method: "like".into(),
                msg_id: id,
                is_history: false,
            },
            gift: None,
        };
        totals.observe(&event, Some(&context));
        assert!(engine
            .apply_at(
                &Contribution {
                    creator_id: "creator",
                    room_id: room,
                    source: "tiktok.like",
                    user: Some(&key),
                    gift: None,
                    option: None,
                    team: None,
                    custom_key: None,
                    metrics: &[("like.count", 10)]
                },
                100
            )
            .is_empty());
    }
    for id in (1..=14).rev() {
        let context = LiveContext {
            unique_id: "creator".into(),
            room_id: "room-a".into(),
            connection_id: "session".into(),
            creator_verified: true,
        };
        let key = id.to_string();
        let event = NativeLiveEvent {
            base: CanonicalLiveEvent::Like(LikeEvent {
                user: EventUser {
                    id,
                    unique_id: format!("viewer{id}"),
                    nickname: format!("Viewer {id}"),
                    ..Default::default()
                },
                count: 10,
                total: 200_000,
            }),
            metadata: EventMetadata {
                method: "like".into(),
                msg_id: id + 100,
                is_history: false,
            },
            gift: None,
        };
        totals.observe(&event, Some(&context));
        engine.apply_at(
            &Contribution {
                creator_id: "creator",
                room_id: "room-a",
                source: "tiktok.like",
                user: Some(&key),
                gift: None,
                option: None,
                team: None,
                custom_key: None,
                metrics: &[("like.count", 10)],
            },
            101,
        );
    }
    for room in rooms {
        let context = LiveContext {
            unique_id: "creator".into(),
            room_id: room.into(),
            connection_id: "session".into(),
            creator_verified: true,
        };
        let legacy = totals.like_leaderboard(&context);
        let snapshot = engine.snapshot(room).unwrap();
        assert_eq!(legacy.len(), snapshot.entries.len());
        for (old, entry) in legacy.iter().zip(snapshot.entries.iter()) {
            assert_eq!(old["userId"].as_str(), Some(entry.key.as_str()));
            assert_eq!(old["score"].as_u64(), Some(entry.score));
            assert_eq!(old["rank"].as_u64(), Some(entry.rank as u64));
            assert_eq!(old["nickname"], format!("Viewer {}", entry.key));
        }
    }
}

#[test]
fn repeated_packets_accumulate_global_and_user_scopes_without_nickname_identity() {
    let totals = LiveTotals::default();
    let mut event = NativeLiveEvent {
        base: CanonicalLiveEvent::Like(LikeEvent {
            user: EventUser {
                id: 1,
                ..Default::default()
            },
            count: 10,
            ..Default::default()
        }),
        metadata: EventMetadata {
            method: "like".into(),
            msg_id: 0,
            is_history: false,
        },
        gift: None,
    };
    assert_eq!(totals.observe(&event, None)["global"]["total"], 10);
    let transition = totals.observe(&event, None);
    assert_eq!(transition["global"]["previous"], 10);
    assert_eq!(transition["global"]["total"], 20);
    assert_eq!(transition["user"]["total"], 20);
    if let CanonicalLiveEvent::Like(l) = &mut event.base {
        l.user.id = 2;
    }
    let transition = totals.observe(&event, None);
    assert_eq!(transition["global"]["total"], 30);
    assert_eq!(transition["user"]["total"], 10);
    if let CanonicalLiveEvent::Like(l) = &mut event.base {
        l.user.id = 0;
    }
    let transition = totals.observe(&event, None);
    assert_eq!(transition["global"]["total"], 40);
    assert!(transition["user"].is_null());
}
