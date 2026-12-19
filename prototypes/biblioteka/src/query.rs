use std::ops::Range;

fn folded_char(c: char, output: &str) -> Option<char> {
    Some(match c {
        'ą' => 'a',
        'ć' => 'c',
        'ę' => 'e',
        'ł' => 'l',
        'ń' => 'n',
        'ó' => 'o',
        'ś' => 's',
        'ź' | 'ż' => 'z',
        // These three combining marks occur in decomposed Polish letters.
        '\u{0328}' if output.ends_with(['a', 'e']) => return None,
        '\u{0301}' if output.ends_with(['c', 'n', 'o', 's', 'z']) => return None,
        '\u{0307}' if output.ends_with('z') => return None,
        other => other,
    })
}

/// Case and Polish accent folding shared by publication and tag searches.
/// Preserves punctuation and spacing, so it also works for substring filters.
pub fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        if let Some(c) = folded_char(c, &folded) {
            folded.push(c);
        }
    }
    folded
}

#[derive(Debug)]
enum Condition {
    Prefix(String),
    Phrase(String),
}

#[derive(Debug, Default)]
pub struct Query {
    conditions: Vec<Condition>,
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
}

fn phrase_starts<'a>(field: &'a str, phrase: &'a str) -> impl Iterator<Item = usize> + 'a {
    let mut next = 0;
    std::iter::from_fn(move || {
        let start = next + field.get(next..)?.find(phrase)?;
        next = start + phrase.chars().next()?.len_utf8();
        Some(start)
    })
    .filter(move |&start| {
        let before = field[..start].chars().next_back();
        let after = field[start + phrase.len()..].chars().next();
        let left_ok = !phrase.starts_with(char::is_alphanumeric)
            || !before.is_some_and(char::is_alphanumeric);
        let right_ok =
            !phrase.ends_with(char::is_alphanumeric) || !after.is_some_and(char::is_alphanumeric);
        left_ok && right_ok
    })
}

impl Query {
    pub fn new(input: &str) -> Self {
        let mut conditions = Vec::new();
        let input = fold(input);
        for (index, part) in input.split(['"', '„', '”', '“']).enumerate() {
            if index % 2 == 0 {
                conditions.extend(words(part).map(|w| Condition::Prefix(w.to_owned())));
            } else {
                let phrase = part.split_whitespace().collect::<Vec<_>>().join(" ");
                if !phrase.is_empty() {
                    conditions.push(Condition::Phrase(phrase));
                }
            }
        }
        Self { conditions }
    }

    /// A field is one uninterrupted text fragment: phrases never cross its ends.
    /// The caller chooses whether to include abstracts, DOI and local PDF text.
    pub fn matches(&self, fields: &[&str]) -> bool {
        if self.conditions.is_empty() {
            return true;
        }
        let mut matched = vec![false; self.conditions.len()];
        let mut remaining = matched.len();
        for field in fields {
            let folded = fold(field);
            let spaced = std::cell::OnceCell::new();
            for (already, condition) in matched.iter_mut().zip(&self.conditions) {
                if *already {
                    continue;
                }
                *already = match condition {
                    Condition::Prefix(prefix) => words(&folded).any(|w| w.starts_with(prefix)),
                    Condition::Phrase(phrase) => {
                        let field = spaced.get_or_init(|| {
                            folded.split_whitespace().collect::<Vec<_>>().join(" ")
                        });
                        phrase_starts(field, phrase).next().is_some()
                    }
                };
                if *already {
                    remaining -= 1;
                }
            }
            if remaining == 0 {
                return true;
            }
        }
        false
    }

    /// Ordered, distinct byte ranges in the original UTF-8 field. Each condition
    /// contributes independently, so a different field may satisfy another term.
    pub fn occurrences(&self, field: &str) -> Vec<Range<usize>> {
        if self.conditions.is_empty() {
            return Vec::new();
        }
        let mut folded = String::with_capacity(field.len());
        let mut spans: Vec<(usize, Range<usize>)> = Vec::new();
        for (start, original) in field.char_indices() {
            let end = start + original.len_utf8();
            for c in original.to_lowercase() {
                let c = folded_char(c, &folded).map(|c| if c.is_whitespace() { ' ' } else { c });
                match c {
                    None => {
                        if let Some((_, span)) = spans.last_mut() {
                            span.end = end;
                        }
                    }
                    Some(' ') if folded.ends_with(' ') => {
                        spans.last_mut().unwrap().1.end = end;
                    }
                    Some(c) => {
                        spans.push((folded.len(), start..end));
                        folded.push(c);
                    }
                }
            }
        }
        let mut hits = Vec::new();
        let mut add = |start: usize, end: usize| {
            let first = spans.partition_point(|(pos, _)| *pos < start);
            let after = spans.partition_point(|(pos, _)| *pos < end);
            hits.push(spans[first].1.start..spans[after - 1].1.end);
        };
        for condition in &self.conditions {
            match condition {
                Condition::Prefix(prefix) => {
                    let mut start = 0;
                    for segment in folded.split_inclusive(|c: char| !c.is_alphanumeric()) {
                        if segment.starts_with(prefix) {
                            add(start, start + prefix.len());
                        }
                        start += segment.len();
                    }
                }
                Condition::Phrase(phrase) => {
                    for start in phrase_starts(&folded, phrase) {
                        add(start, start + phrase.len());
                    }
                }
            }
        }
        hits.sort_unstable_by_key(|r| (r.start, r.end));
        hits.dedup();
        hits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_terms_can_be_found_in_separate_fields_in_any_order() {
        let query = Query::new("archeo Lodz");
        assert!(query.matches(&["Łódź", "Archeologia eksperymentalna"]));
        assert!(!query.matches(&["Łódź", "Zooarcheologia"]));
        assert!(!query.matches(&["Archeologia eksperymentalna"]));
        assert!(Query::new("").matches(&[]));
    }

    #[test]
    fn exact_phrase_preserves_order_and_requires_whole_words_in_one_fragment() {
        let query = Query::new("\"historia Warszawy\" mapa");
        assert!(query.matches(&["Poznaj: historia\n Warszawy.", "mapami"]));
        assert!(!query.matches(&["historia", "Warszawy", "mapa"]));
        assert!(!query.matches(&["Warszawy historia", "mapa"]));
        assert!(!query.matches(&["prehistoria Warszawy", "mapa"]));
        assert!(!Query::new("„archeo”").matches(&["archeologia"]));
    }

    #[test]
    fn polish_folding_preserves_original_word_separators() {
        assert_eq!(fold("ZAŻÓŁĆ, GĘŚLĄ JAŹŃ"), "zazolc, gesla jazn");
        assert_eq!(fold("Ło\u{301}dz\u{301}"), "lodz");
        assert!(Query::new("\"10.1234/Łódź\"").matches(&["doi: 10.1234/Lodz"]));
    }

    #[test]
    fn occurrences_map_repeated_terms_to_original_utf8_spelling() {
        let field = "Łódzkie, ŁO\u{301}DZ\u{301}  źródła\n i  źródła";
        let hits = Query::new("lodz lodz \"źródła i\" nieobecny").occurrences(field);
        assert_eq!(
            hits.into_iter().map(|r| &field[r]).collect::<Vec<_>>(),
            ["Łódz", "ŁO\u{301}DZ\u{301}", "źródła\n i"]
        );
        let field = "a a a";
        assert_eq!(Query::new("\"a a\"").occurrences(field), [0..3, 2..5]);
    }
}
