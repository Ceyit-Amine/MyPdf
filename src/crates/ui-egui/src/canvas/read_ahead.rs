//! Keep nearby page requests alive across wheel pauses. The framework already
//! requests one adjacent row at rest and two in the direction of movement.

const EXTRA_BYTES: f64 = 48.0 * 1024.0 * 1024.0;

/// Estimate RGBA cost at device resolution. Limit both the number and the
/// combined pixel footprint, especially on high-DPI screens and at large zoom.
pub(super) fn extend(keep: &mut Vec<usize>, sizes: &[(f32, f32)], current: usize, scale: f32) {
    if current >= sizes.len() || !scale.is_finite() || scale <= 0.0 {
        return;
    }
    let mut budget = EXTRA_BYTES;
    let end = current.saturating_add(5).min(sizes.len());
    for page in current + 1..end {
        let (w, h) = sizes[page];
        let bytes = (f64::from(w) * f64::from(scale)).ceil() * (f64::from(h) * f64::from(scale)).ceil() * 4.0;
        if !bytes.is_finite() || bytes <= 0.0 || bytes > budget {
            break;
        }
        budget -= bytes;
        keep.push(page);
    }
}

#[cfg(test)]
mod tests {
    use super::extend;

    #[test]
    fn bounded_window_and_end_of_file() {
        let sizes = [(600., 800.); 20];
        let mut pages = Vec::new();
        extend(&mut pages, &sizes, 0, 2.);
        assert_eq!(pages, [1, 2, 3, 4]);
        pages.clear();
        extend(&mut pages, &sizes, 18, 2.);
        assert_eq!(pages, [19]);
        pages.clear();
        extend(&mut pages, &sizes, 19, 2.);
        extend(&mut pages, &[], 0, 2.);
        assert!(pages.is_empty());
    }

    #[test]
    fn high_dpi_and_large_pages_reduce_lookahead() {
        let sizes = [(600., 800.); 10];
        let mut pages = Vec::new();
        extend(&mut pages, &sizes, 0, 3.);
        assert_eq!(pages, [1, 2]);
        pages.clear();
        extend(&mut pages, &sizes, 0, 8.);
        extend(&mut pages, &sizes, 0, f32::NAN);
        assert!(pages.is_empty());
    }
}
