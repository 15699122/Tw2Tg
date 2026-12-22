# storage-archive-recovery

- **Path / entry:** `crates/xarchive-storage/src/archive_recovery.rs` plus child
  modules `archive_recovery/{dispatch,v2_journal,finalization}.rs`.
- **Responsibility:** provide the durable V2 journal, manifest and finalization
  database capability that archival recovery reads and advances, plus read-only
  fail-closed detection (`ArchiveRecoveryDispatch::RetiredV1`) for retired V1
  contracts and residual `archive_recovery_journal` rows.
- **Owner:** Cross-platform Owner.
- **Depends on:** the crate `Database` connection, recovery contract/phase enums
  and `StorageError`.
- **Depended on by:** `ArchiveService` recovery paths and `ArchiveRecoveryDispatch`
  consumers.
- **Public contract:** `ArchiveRecoveryContract::InternalV1`,
  `ArchiveRecoveryJournalRecord` and `v1_journal.rs` were retired in L-01 Phase B.
  `ArchiveRecoveryContract::InternalRenameV2`, `ArchiveRecoveryDispatch`
  (now `Legacy | RetiredV1 | InternalRenameV2 | Unknown(i64)`),
  `ArchiveRecoveryManifestV2Record` and `ArchiveRecoveryPhase` remain exported.
  Migration `0016_archive_recovery_journal.sql` is preserved intact.
- **Compatibility entry:** `mod archive_recovery;` and the `lib.rs` re-exports
  remain in place. Read-only `SELECT 1 FROM archive_recovery_journal WHERE job_id = ?1 AND phase IN ('PREPARED','COMMITTED')`
  guards remain in `dispatch.rs` and `database/jobs/lifecycle.rs` so legacy
  unfinished V1 rows fail closed without replay or overwrite.
- **State and ownership:** this module owns durable rows only. It never performs
  admission and never mints a `PublicationPermit`.
- **Failure behaviour:** unchanged. Transactions stay whole per call; CAS comparisons,
  attempt fencing and phase monotonicity are still inside the same method bodies.
- **Visibility:** `v2_journal_state` is `pub(super)` so the sibling `v2_journal` and
  `finalization` files can call it; that matches its previous private `impl` reach
  inside the module. Everything else stays `pub` as before.
- **Tests:** `crates/xarchive-storage/src/tests/archive_recovery/` (31 suites),
  unchanged.
- **Gates to re-run:** Storage lib regression; Desktop lib regression.
- **Exceptions:** none.
- **Open questions:** none. The architecture baseline for this split was resealed
  in `4378e969` after review; the current gate reports 0 findings at
  `445c6dde`.
- **Related:** [storage archive recovery manifest](storage-archive-recovery-manifest.md),
  [storage archive service](storage-archive-service.md),
  [storage tests](storage-tests.md).
