//! Property-based tests for the bounds-check core (project plan §9).
//!
//! Properties proven:
//!  1. offset <= buffer_len
//!  2. size   <= buffer_len - offset
//!  3. end    = offset + size
//!  4. end    <= buffer_len
//!  5. no integer overflow (checked arithmetic; input space covers usize::MAX)

use cadaver::pe::reader::checked_range;
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2048))]

    /// Property 3 + 4: a successful range always satisfies
    /// `end = offset + size` and `end <= buffer_len`.
    #[test]
    fn range_end_is_offset_plus_size_within_bounds(
        len in 0usize..100_000,
        offset in 0usize..100_000,
        size in 0usize..100_000,
    ) {
        if let Some((start, end)) = checked_range(len, offset, size) {
            prop_assert_eq!(start, offset);
            prop_assert_eq!(end, offset + size);           // property 3
            prop_assert!(end <= len);                      // property 4
            prop_assert!(start <= end);                    // no wrap-around
        }
    }

    /// Property 1 + 2: success implies offset <= len and size <= len - offset.
    #[test]
    fn success_implies_preconditions(
        len in 0usize..100_000,
        offset in 0usize..100_000,
        size in 0usize..100_000,
    ) {
        if checked_range(len, offset, size).is_some() {
            prop_assert!(offset <= len);                   // property 1
            prop_assert!(size <= len - offset);            // property 2
        }
    }

    /// Failure is exact: a range fails iff it would overflow or exceed len.
    #[test]
    fn failure_iff_out_of_bounds_or_overflow(
        len in 0usize..1_000_000,
        offset in 0usize..1_000_000,
        size in 0usize..1_000_000,
    ) {
        let expected_ok = offset <= len
            && size <= len - offset
            && offset.checked_add(size).is_some();
        prop_assert_eq!(checked_range(len, offset, size).is_some(), expected_ok);
    }

    /// Property 5: no overflow even at the very top of the address space.
    #[test]
    fn extreme_values_never_overflow(
        offset in (usize::MAX - 64)..=usize::MAX,
        size in 0usize..128,
    ) {
        // With len = usize::MAX (a "hypothetically infinite" buffer), the
        // computation must still not wrap: either a correct range or None.
        if let Some((start, end)) = checked_range(usize::MAX, offset, size) {
            prop_assert_eq!(start, offset);
            prop_assert!(end >= start);                    // no wrap
        }
        // And a real-world short buffer must always reject it.
        prop_assert!(checked_range(16, offset, size).is_none());
    }

    /// Zero-size ranges are always valid exactly when the offset is in range.
    #[test]
    fn zero_size_at_offset(len in 0usize..10_000, offset in 0usize..10_000) {
        prop_assert_eq!(
            checked_range(len, offset, 0).is_some(),
            offset <= len
        );
    }
}
