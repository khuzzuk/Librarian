use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const WINDOW: Duration = Duration::from_secs(5);

#[derive(Default)]
pub(super) struct Progress {
    pub stage: String,
    pub checked: usize,
    pub queued: usize,
    pub read: Option<(u64, u64)>,
    pub percent: u8,
    file: PathBuf,
    started: Option<Instant>,
    confirmed: u64,
    recent: VecDeque<(Instant, u64)>,
}

impl Progress {
    pub fn preparing(&self) -> bool {
        self.started.is_none()
    }
    pub fn stage(&mut self, label: String) {
        self.stage = label;
        self.read = None;
    }
    pub fn begin_file(&mut self, path: &Path, now: Instant) {
        self.file = path.to_owned();
        self.stage.clear();
        self.started.get_or_insert(now);
    }

    pub fn report(&mut self, bytes: u64, total: u64, now: Instant) {
        if total > 0 {
            self.percent = ((u128::from(bytes) * 100 / u128::from(total)).min(100)) as u8;
        }
        while self
            .recent
            .front()
            .is_some_and(|(t, _)| now.duration_since(*t) >= WINDOW)
        {
            self.recent.pop_front();
        }
        let delta = bytes.saturating_sub(self.confirmed);
        if delta > 0 {
            self.recent.push_back((now, delta));
            self.confirmed = bytes;
        }
    }

    fn rates(&self, now: Instant) -> Option<(f64, f64)> {
        let elapsed = now.duration_since(self.started?).as_secs_f64();
        if self.confirmed == 0 || elapsed == 0. {
            return None;
        }
        let recent: u64 = self
            .recent
            .iter()
            .filter(|(t, _)| now.duration_since(*t) < WINDOW)
            .map(|(_, n)| *n)
            .sum();
        Some((
            recent as f64 / elapsed.min(WINDOW.as_secs_f64()),
            self.confirmed as f64 / elapsed,
        ))
    }

    pub fn tooltip(&self, now: Instant) -> String {
        if self.started.is_none() {
            let stage = if self.stage.is_empty() {
                "Przygotowywanie kopii Katalogu…"
            } else {
                &self.stage
            };
            let mut text = format!(
                "{stage}\nSprawdzone pliki: {} · Do wysłania: {}",
                self.checked, self.queued
            );
            if let Some((bytes, total)) = self.read {
                text.push_str(&format!(
                    "\nOdczytano {:.1} z {:.1} MiB",
                    bytes as f64 / 1048576.,
                    total as f64 / 1048576.
                ));
            }
            return text;
        }
        let (current, average) = self
            .rates(now)
            .map(|(c, a)| (rate(c), rate(a)))
            .unwrap_or_else(|| ("—".into(), "—".into()));
        let mut text = format!(
            "Plik: {}\nAktualna prędkość: {current}\nŚrednia prędkość: {average}",
            self.file.display()
        );
        if !self.stage.is_empty() {
            text.push('\n');
            text.push_str(&self.stage);
        }
        text
    }
}

fn rate(mut value: f64) -> String {
    for unit in ["B/s", "KiB/s", "MiB/s", "GiB/s"] {
        if value < 1024. || unit == "GiB/s" {
            return if unit == "B/s" {
                format!("{value:.0} {unit}")
            } else {
                format!("{value:.1} {unit}").replace('.', ",")
            };
        }
        value /= 1024.;
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tooltip_tracks_session_across_files_retries_and_idle_time() {
        let mut p = Progress::default();
        let start = Instant::now();
        let at = |s| start + Duration::from_secs(s);
        assert!(p.tooltip(start).contains("Przygotowywanie"));
        p.begin_file(Path::new("A/notes.pdf"), start);
        assert!(p.tooltip(start).contains("Aktualna prędkość: —"));
        p.report(4096, 8192, at(2));
        p.report(4096, 8192, at(3));
        p.begin_file(Path::new("B/notes.pdf"), at(3));
        p.report(8192, 8192, at(6));
        assert_eq!(p.rates(at(8)), Some((4096. / 5., 1024.)));
        assert!(p.tooltip(at(8)).contains("B/notes.pdf"));
        assert!(p.tooltip(at(8)).contains("Średnia prędkość: 1,0 KiB/s"));
        assert_eq!(p.rates(at(16)), Some((0., 512.)));
    }
}
