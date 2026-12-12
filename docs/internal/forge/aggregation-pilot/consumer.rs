use aggregation_core::{AggregationCore, Error};

/// A batch of warehouse barcode scans supplies weighted counts by SKU.
fn scans() -> AggregationCore {
    let mut counts = AggregationCore::new(2);
    for (sku, boxes, units_per_box) in [("sku-b", 2, 3), ("sku-a", 3, 2)] {
        counts.apply(sku, boxes, units_per_box).unwrap();
    }
    counts
}

#[test]
fn scan_totals_rank_ties_by_sku_and_keep_scores_when_a_scan_is_rejected() {
    let mut counts = scans();
    let rows = counts.top(3).collect::<Vec<_>>();
    assert_eq!(rows, [("sku-a", 6), ("sku-b", 6)]);
    assert!(counts.is_in_top("sku-a", 1));
    assert_eq!(counts.apply("sku-c", 1, 1), Err(Error::Capacity));
    assert_eq!(counts.apply("sku-a", u64::MAX, 2), Err(Error::Overflow));
    assert_eq!(counts.apply("sku-a", u64::MAX - 6, 1), Err(Error::Overflow));
    assert_eq!(counts.apply("", 1, 1), Err(Error::InvalidKey));
    assert_eq!(counts.apply(&"é".repeat(257), 1, 1), Err(Error::InvalidKey));
    assert_eq!(counts.apply("sku-c", 0, 1), Ok(()));
    assert_eq!(
        counts.top(3).collect::<Vec<_>>(),
        [("sku-a", 6), ("sku-b", 6)]
    );
    assert_eq!(
        (counts.total(), counts.participants(), counts.revision()),
        (12, 2, 2)
    );
}

#[test]
fn correcting_a_scan_can_replace_a_sku_at_capacity_and_expire_a_pick() {
    let mut counts = scans();
    assert_eq!(
        counts.reassign("sku-a", "sku-c", 7, 0),
        Err(Error::InsufficientScore)
    );
    assert_eq!(
        counts.reassign("sku-a", "sku-c", 1, 0),
        Err(Error::Capacity)
    );
    assert_eq!(
        counts.reassign("sku-a", "sku-b", 1, u64::MAX),
        Err(Error::Overflow)
    );
    assert_eq!(
        counts.reassign("sku-a", "sku-a", 1, 0),
        Err(Error::InvalidKey)
    );
    assert_eq!(counts.remove("sku-b", 7), Err(Error::InsufficientScore));
    assert_eq!(
        counts.top(3).collect::<Vec<_>>(),
        [("sku-a", 6), ("sku-b", 6)]
    );
    assert_eq!(
        (counts.total(), counts.participants(), counts.revision()),
        (12, 2, 2)
    );

    assert_eq!(counts.reassign("sku-a", "sku-c", 6, 1), Ok(true));
    assert_eq!(counts.remove("sku-b", 6), Ok(true));
    assert_eq!(counts.top(3).collect::<Vec<_>>(), [("sku-c", 7)]);
    assert_eq!(
        (counts.total(), counts.participants(), counts.revision()),
        (7, 1, 4)
    );
}

#[test]
fn partial_scan_corrections_keep_skus_with_remaining_units() {
    let mut counts = scans();

    assert_eq!(counts.reassign("sku-a", "sku-b", 3, 0), Ok(false));
    assert_eq!(counts.score("sku-a"), Some(3));
    assert_eq!(counts.score("sku-b"), Some(9));

    assert_eq!(counts.remove("sku-b", 2), Ok(false));
    assert_eq!(counts.score("sku-b"), Some(7));
    assert_eq!(counts.participants(), 2);
}
