//! Merge of tail-chunks of a growing log file (pure, no I/O).
//!
//! The UI asks the remote for `tail -n (have + 200)`; the answer overlaps the
//! lines already held. [`merge_tail`] joins them without duplicating lines.

/// Lines requested per chunk (first load and each "load older" step).
pub const LOG_CHUNK: usize = 200;

/// Minimum overlap (in lines) to trust a partial overlap between two tails.
const MIN_OVERLAP: usize = 3;

/// Number of lines to ask the remote for when `have` lines are already held.
pub fn next_tail_limit(have: usize) -> usize {
    have + LOG_CHUNK
}

/// True when a fetch for older lines added nothing new, i.e. the file has nothing
/// older. Judged by growth, not by line counts: remote line counts drift from what
/// was requested (blank lines, truncation), which made paging stop after one page.
pub fn is_exhausted(added: usize) -> bool {
    added == 0
}

fn find_sub(hay: &[String], needle: &[String]) -> Option<usize> {
    if needle.is_empty() || needle.len() > hay.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Longest k >= `min` such that the last k of `a` equal the first k of `b`.
fn longest_suffix_prefix(a: &[String], b: &[String], min: usize) -> Option<usize> {
    let max = a.len().min(b.len());
    (min..=max).rev().find(|&k| a[a.len() - k..] == b[..k])
}

/// Merge a freshly fetched tail `fetched` into the lines already held `existing`.
///
/// Duplicated lines are dropped. If the two share no trustworthy overlap
/// (e.g. the file was rotated) the fetched tail replaces what was held.
pub fn merge_tail(existing: &[String], fetched: &[String]) -> Vec<String> {
    if existing.is_empty() {
        return fetched.to_vec();
    }
    if fetched.is_empty() {
        return existing.to_vec();
    }
    if find_sub(fetched, existing).is_some() {
        return fetched.to_vec();
    }
    if find_sub(existing, fetched).is_some() {
        return existing.to_vec();
    }
    let min = MIN_OVERLAP.min(existing.len()).min(fetched.len());
    let older = longest_suffix_prefix(fetched, existing, min);
    let newer = longest_suffix_prefix(existing, fetched, min);
    match (older, newer) {
        (Some(k), n) if n.map_or(true, |m| k >= m) => {
            let mut out = fetched[..fetched.len() - k].to_vec();
            out.extend_from_slice(existing);
            out
        }
        (_, Some(k)) => {
            let mut out = existing.to_vec();
            out.extend_from_slice(&fetched[k..]);
            out
        }
        _ => fetched.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(r: std::ops::Range<usize>) -> Vec<String> {
        r.map(|i| format!("line {i}")).collect()
    }

    #[test]
    fn limit_grows_by_chunk() {
        assert_eq!(next_tail_limit(0), 200);
        assert_eq!(next_tail_limit(200), 400);
    }

    #[test]
    fn exhausted_only_when_nothing_new_was_added() {
        assert!(is_exhausted(0));
        assert!(
            !is_exhausted(1),
            "a short but non-empty page is not the end"
        );
        assert!(!is_exhausted(199));
    }

    #[test]
    fn empty_existing_takes_fetched() {
        assert_eq!(merge_tail(&[], &v(0..5)), v(0..5));
    }

    #[test]
    fn older_chunk_is_prepended_without_duplicates() {
        // held 800..1000, fetched tail 600..1000
        assert_eq!(merge_tail(&v(800..1000), &v(600..1000)), v(600..1000));
    }

    #[test]
    fn older_chunk_when_file_grew_meanwhile() {
        // held 800..1000; fetched 604..1004 (4 new lines appended)
        assert_eq!(merge_tail(&v(800..1000), &v(604..1004)), v(604..1004));
    }

    #[test]
    fn refresh_appends_only_new_lines() {
        // held 600..1000; fetched newest 200 = 810..1010
        assert_eq!(merge_tail(&v(600..1000), &v(810..1010)), v(600..1010));
    }

    #[test]
    fn fetched_older_part_overlapping_prefix() {
        // held 800..1000, fetched 700..850 (partial overlap at the seam)
        assert_eq!(merge_tail(&v(800..1000), &v(700..850)), v(700..1000));
    }

    #[test]
    fn identical_tail_is_unchanged() {
        assert_eq!(merge_tail(&v(0..50), &v(0..50)), v(0..50));
    }

    #[test]
    fn rotated_file_replaces() {
        let new: Vec<String> = (0..10).map(|i| format!("fresh {i}")).collect();
        assert_eq!(merge_tail(&v(0..50), &new), new);
    }

    #[test]
    fn tiny_coincidental_overlap_is_not_trusted() {
        let held = vec![
            "a".to_string(),
            "x".into(),
            "x".into(),
            "x".into(),
            "x".into(),
        ];
        let fetched = vec!["q".to_string(), "r".into(), "s".into(), "x".into()];
        // only 1 line overlaps (< MIN_OVERLAP) -> treated as rotation
        assert_eq!(merge_tail(&held, &fetched), fetched);
    }
}
