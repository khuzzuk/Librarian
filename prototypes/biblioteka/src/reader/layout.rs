use crate::pdf::Page;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Layout {
    #[default]
    Auto,
    Single,
    Double,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) enum Zoom {
    #[default]
    Fit,
    Height,
    Width,
    Percent(u16),
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Settings {
    pub layout: Layout,
    pub zoom: Zoom,
    pub flipped: bool,
    pub separate: BTreeSet<usize>,
}
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Spread {
    pub left: Option<usize>,
    pub right: Option<usize>,
    pub paired: bool,
}
impl Spread {
    pub fn first(self) -> usize {
        self.left.or(self.right).unwrap_or(0)
    }
    pub fn last(self) -> usize {
        self.right.or(self.left).unwrap_or(0)
    }
    pub fn other(self, page: usize) -> Option<usize> {
        [self.left, self.right]
            .into_iter()
            .flatten()
            .find(|&n| n != page)
    }
}

fn numeral(s: &str) -> Option<usize> {
    let s = s.trim_matches(['–', '—', '-', '(', ')', '[', ']', '.']);
    if let Ok(n) = s.parse::<usize>() {
        return (1..=99999).contains(&n).then_some(n);
    }
    let lower = s.to_ascii_lowercase();
    let mut rest = lower.as_str();
    let mut n = 0;
    for (symbol, v) in [
        ("c", 100),
        ("xc", 90),
        ("l", 50),
        ("xl", 40),
        ("x", 10),
        ("ix", 9),
        ("v", 5),
        ("iv", 4),
        ("i", 1),
    ] {
        while let Some(tail) = rest.strip_prefix(symbol) {
            n += v;
            rest = tail;
        }
    }
    (rest.is_empty() && n > 0 && n < 400).then_some(n)
}

fn corner(page: &Page) -> Option<(usize, bool)> {
    let mut candidates = page.words.iter().filter_map(|w| {
        let [l, t, r, b] = w.rect;
        let x = (l + r) / (2. * page.width);
        let y = (t + b) / (2. * page.height);
        if (0.13..=0.87).contains(&y) || (0.27..=0.73).contains(&x) {
            return None;
        }
        Some((numeral(&w.text)?, x > 0.5))
    });
    let candidate = candidates.next()?;
    candidates.all(|c| c == candidate).then_some(candidate)
}

pub(super) fn spreads(pages: &[Page], prefs: &Settings) -> Vec<Spread> {
    if prefs.layout == Layout::Single {
        return (0..pages.len())
            .map(|page| Spread {
                left: Some(page),
                ..Default::default()
            })
            .collect();
    }
    let mut ratios: Vec<_> = pages.iter().map(|p| p.width / p.height).collect();
    ratios.sort_by(f32::total_cmp);
    let typical = ratios
        .get(ratios.len().saturating_sub(1) / 2)
        .copied()
        .unwrap_or(1.);
    let wide: Vec<_> = pages
        .iter()
        .map(|p| p.width / p.height > 1.10 && p.width / p.height > 1.45 * typical)
        .collect();
    let mut positions = Vec::new();
    let mut pos = 0usize;
    for &w in &wide {
        positions.push(pos);
        pos += if w { 2 } else { 1 };
    }
    let mut anchors = BTreeMap::new();
    let mut previous = None;
    for (i, p) in pages.iter().enumerate() {
        if wide[i] {
            continue;
        }
        if let Some((num, right)) = corner(p) {
            if let Some((j, old, side)) = previous {
                let distance = positions[i] - positions[j];
                if distance <= 8 && distance % 2 == 1 && num == old + distance && right != side {
                    anchors.insert(j, side);
                    anchors.insert(i, right);
                }
            }
            previous = Some((i, num, right));
        }
    }
    let paired =
        prefs.layout == Layout::Double || (prefs.layout == Layout::Auto && !anchors.is_empty());
    let mut views: Vec<Spread> = vec![];
    for i in 0..pages.len() {
        if !paired || wide[i] || prefs.separate.contains(&i) {
            views.push(Spread {
                left: Some(i),
                ..Default::default()
            });
            continue;
        }
        let anchor = anchors
            .range(..=i)
            .next_back()
            .or_else(|| anchors.range(i..).next());
        let right = if i == 0 && !anchors.contains_key(&0) {
            true
        } else {
            anchor.map_or(positions[i] % 2 == 0, |(&j, &r)| {
                r ^ (positions[i].abs_diff(positions[j]) % 2 == 1)
            }) ^ prefs.flipped
        };
        if right
            && let Some(view) = views.last_mut()
            && view.paired
            && view.right.is_none()
        {
            view.right = Some(i);
        } else {
            views.push(Spread {
                left: (!right).then_some(i),
                right: right.then_some(i),
                paired: true,
            });
        }
    }
    views
}
#[cfg(test)]
mod tests {
    use super::*;
    fn page(number: Option<(usize, bool)>, wide: bool) -> Page {
        let words = number
            .into_iter()
            .map(|(n, right)| {
                let x = if right { 375. } else { 15. };
                crate::pdf::Word {
                    text: n.to_string(),
                    rect: [x, 570., x + 10., 580.],
                }
            })
            .collect();
        Page {
            width: if wide { 800. } else { 400. },
            height: 600.,
            words,
        }
    }
    #[test]
    fn book_pairs_cover_blank_and_foldout() {
        let pages = vec![
            page(None, false),
            page(Some((2, false)), false),
            page(Some((3, true)), false),
            page(None, true),
            page(None, false),
            page(Some((7, true)), false),
            page(Some((8, false)), false),
            page(Some((9, true)), false),
        ];
        let prefs = Settings::default();
        let v = spreads(&pages, &prefs);
        assert_eq!(
            v.iter().map(|s| (s.left, s.right)).collect::<Vec<_>>(),
            [
                (None, Some(0)),
                (Some(1), Some(2)),
                (Some(3), None),
                (Some(4), Some(5)),
                (Some(6), Some(7))
            ]
        );
        assert!(!v[2].paired);
        let mut prefs = Settings {
            flipped: true,
            ..Default::default()
        };
        assert!(spreads(&pages, &prefs).iter().any(|s| s.right == Some(1)));
        prefs.separate.insert(2);
        assert!(
            spreads(&pages, &prefs)
                .iter()
                .any(|s| s.left == Some(2) && !s.paired)
        );
    }
    #[test]
    fn scans_need_manual_pairing_and_numbered_extract_can_start_on_left() {
        let scans = vec![page(None, false); 4];
        assert!(
            spreads(&scans, &Settings::default())
                .iter()
                .all(|s| !s.paired)
        );
        let v = spreads(
            &scans,
            &Settings {
                layout: Layout::Double,
                ..Default::default()
            },
        );
        assert_eq!((v[0].left, v[0].right), (None, Some(0)));
        let v = spreads(
            &[
                page(Some((16, false)), false),
                page(Some((17, true)), false),
            ],
            &Settings::default(),
        );
        assert_eq!((v[0].left, v[0].right), (Some(0), Some(1)));
    }
}
