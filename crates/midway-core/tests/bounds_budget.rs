use midway_core::{ArchiveEntryMeta, BoundsError, MidwayError, check_archive_budget};

#[track_caller]
fn assert_budget_exceeded(entries: &[ArchiveEntryMeta]) {
    let mut write_calls = 0;
    let err = check_archive_budget(entries, || write_calls += 1)
        .expect_err("archive must exceed the budget");
    assert_eq!(write_calls, 0);
    assert_eq!(err, BoundsError::ArchiveBudgetExceeded);

    let error = MidwayError::from(err);
    assert_eq!(error.details().code, "MW-BND-001");
    assert_eq!(error.details().exit_code, 40);
    assert!(!error.details().retryable);
}

#[test]
fn single_valid_entry_returns_ok_with_zero_writes() {
    let entry = ArchiveEntryMeta {
        declared_uncompressed: 100,
        compressed: 1,
    };
    let mut write_calls = 0;
    let result = check_archive_budget(&[entry], || write_calls += 1);

    assert_eq!(result, Ok(()));
    assert_eq!(write_calls, 0);
}

#[test]
fn too_many_entries_returns_mw_bnd_001() {
    let entry = ArchiveEntryMeta {
        declared_uncompressed: 1,
        compressed: 1,
    };
    let entries = vec![entry; 10_001];
    assert_budget_exceeded(&entries);
}

#[test]
fn entry_over_64_mib_returns_mw_bnd_001() {
    assert_budget_exceeded(&[ArchiveEntryMeta {
        declared_uncompressed: 67_108_865,
        compressed: 67_108_865,
    }]);
}

#[test]
fn total_over_256_mib_returns_mw_bnd_001() {
    let full = ArchiveEntryMeta {
        declared_uncompressed: 67_108_864,
        compressed: 67_108_864,
    };
    let extra_byte = ArchiveEntryMeta {
        declared_uncompressed: 1,
        compressed: 1,
    };
    assert_budget_exceeded(&[full, full, full, full, extra_byte]);
}

#[test]
fn compression_ratio_over_100_returns_mw_bnd_001() {
    assert_budget_exceeded(&[ArchiveEntryMeta {
        declared_uncompressed: 101,
        compressed: 1,
    }]);
}

#[test]
fn zero_compressed_size_returns_mw_bnd_001() {
    for declared_uncompressed in [0, 1] {
        assert_budget_exceeded(&[ArchiveEntryMeta {
            declared_uncompressed,
            compressed: 0,
        }]);
    }
}
