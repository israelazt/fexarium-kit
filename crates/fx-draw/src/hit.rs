//! Clickable areas.

use crate::Rect;

/// An area that does something; what, only the app knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit<T> {
    /// Where.
    pub area: Rect,
    /// The app's own value.
    pub target: T,
}

/// What is at (`x`, `y`): where areas overlap, the last one painted wins.
pub fn hit_at<T: Clone>(hits: &[Hit<T>], x: i32, y: i32) -> Option<T> {
    hits.iter()
        .rev()
        .find(|hit| hit.area.contains(x, y))
        .map(|hit| hit.target.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_hit_painted_wins() {
        let at = |x, target| Hit {
            area: Rect::new(x, 0, 10, 10),
            target,
        };
        let hits = [at(0, 1), at(5, 2)];
        assert_eq!(hit_at(&hits, 2, 2), Some(1));
        assert_eq!(hit_at(&hits, 7, 2), Some(2));
        assert_eq!(hit_at(&hits, 99, 2), None);
    }
}
