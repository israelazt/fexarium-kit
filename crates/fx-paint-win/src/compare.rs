//! Comparing two pictures pixel by pixel.

/// How two pictures differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Diff {
    /// Pixels that are not equal.
    pub pixels: usize,
    /// The largest difference in any channel.
    pub max_delta: u8,
}

/// Compares two pictures of 4 bytes per pixel. Extra pixels of the longer one count as fully
/// different.
pub fn compare(a: &[u8], b: &[u8]) -> Diff {
    let mut diff = Diff::default();
    for (x, y) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
        let delta = x.iter().zip(y).map(|(p, q)| p.abs_diff(*q)).max();
        if let Some(delta @ 1..) = delta {
            diff.pixels += 1;
            diff.max_delta = diff.max_delta.max(delta);
        }
    }
    let extra = a.len().abs_diff(b.len()) / 4;
    if extra > 0 {
        diff.pixels += extra;
        diff.max_delta = u8::MAX;
    }
    diff
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_counts_the_pixels_that_differ_and_by_how_much() {
        let a = [0, 0, 0, 255, 10, 10, 10, 255];
        let b = [0, 0, 0, 255, 10, 13, 10, 255];
        assert_eq!(compare(&a, &a), Diff::default());
        assert_eq!(
            compare(&a, &b),
            Diff {
                pixels: 1,
                max_delta: 3
            }
        );
        assert_eq!(compare(&a, &a[..4]).max_delta, 255);
    }
}
