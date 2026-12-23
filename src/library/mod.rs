use lofty::file::AudioFile;
use lofty::prelude::*;
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use rand::Rng;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackMetadata {
    pub path: PathBuf,
    pub file_name: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: u64,
}

impl TrackMetadata {
    pub fn display_title(&self) -> String {
        if !self.artist.is_empty() && !self.title.is_empty() {
            format!("{} - {}", self.artist, self.title)
        } else if !self.title.is_empty() {
            self.title.clone()
        } else {
            self.file_name.clone()
        }
    }

    pub fn formatted_duration(&self) -> String {
        format_mm_ss(self.duration_secs)
    }
}

pub fn format_mm_ss(secs: u64) -> String {
    let mins = secs / 60;
    let rem = secs % 60;
    format!("{mins:02}:{rem:02}")
}

pub fn is_audio_file(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "mp3" | "flac" | "wav" | "ogg" | "m4a" | "aac"
    )
}

pub fn list_audio_subfolders(dir: &Path, library: &[TrackMetadata]) -> Vec<(PathBuf, usize)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<(PathBuf, usize)> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| !s.starts_with('.'))
                    .unwrap_or(false)
        })
        .filter_map(|p| {
            let count = library.iter().filter(|t| t.path.starts_with(&p)).count();
            if count > 0 { Some((p, count)) } else { None }
        })
        .collect();
    dirs.sort_by(|a, b| a.0.cmp(&b.0));
    dirs
}

pub fn scan_library(root: &Path) -> Vec<TrackMetadata> {
    let mut tracks = Vec::new();
    if !root.exists() {
        return tracks;
    }

    for entry in WalkDir::new(root)
        .follow_links(true)
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if !path.is_file() || !is_audio_file(path) {
            continue;
        }
        tracks.push(read_track_metadata(path));
    }

    tracks.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    tracks
}

pub fn read_track_metadata(path: &Path) -> TrackMetadata {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Desconhecido")
        .to_string();

    let mut title = String::new();
    let mut artist = String::new();
    let mut album = String::new();
    let mut duration_secs = 0;

    if let Ok(tagged_file) = lofty::read_from_path(path) {
        duration_secs = tagged_file.properties().duration().as_secs();
        if let Some(tag) = tagged_file
            .primary_tag()
            .or_else(|| tagged_file.first_tag())
        {
            title = tag.title().map(|s| s.to_string()).unwrap_or_default();
            artist = tag.artist().map(|s| s.to_string()).unwrap_or_default();
            album = tag.album().map(|s| s.to_string()).unwrap_or_default();
        }
    }

    TrackMetadata {
        path: path.to_path_buf(),
        file_name,
        title,
        artist,
        album,
        duration_secs,
    }
}

pub fn fuzzy_search<'a>(tracks: &'a [TrackMetadata], query: &str) -> Vec<&'a TrackMetadata> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return tracks.iter().collect();
    }

    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(trimmed, CaseMatching::Ignore, Normalization::Smart);
    let mut buf = Vec::new();
    let mut scored: Vec<(u32, &'a TrackMetadata)> = tracks
        .iter()
        .filter_map(|track| {
            let haystack = format!(
                "{} {} {} {}",
                track.file_name,
                track.artist,
                track.title,
                track.path.display()
            );
            let score = pattern.score(Utf32Str::new(&haystack, &mut buf), &mut matcher)?;
            Some((score, track))
        })
        .collect();

    scored.sort_by_key(|a| std::cmp::Reverse(a.0));
    scored.into_iter().map(|(_, t)| t).collect()
}

#[derive(Debug, Clone)]
pub struct PlaylistQueue {
    pub items: Vec<TrackMetadata>,
    pub current_index: Option<usize>,
    pub shuffle: bool,
    pub repeat: bool,
    pub auto_mode: bool,
}

impl Default for PlaylistQueue {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            current_index: None,
            shuffle: false,
            repeat: true,
            auto_mode: true,
        }
    }
}

impl PlaylistQueue {
    pub fn enqueue(&mut self, track: TrackMetadata) {
        self.items.push(track);
        if self.current_index.is_none() && !self.items.is_empty() {
            self.current_index = Some(0);
        }
    }

    pub fn remove(&mut self, idx: usize) {
        if idx >= self.items.len() {
            return;
        }
        self.items.remove(idx);
        if self.items.is_empty() {
            self.current_index = None;
        } else if let Some(cur) = self.current_index {
            if idx < cur {
                self.current_index = Some(cur - 1);
            } else if cur >= self.items.len() {
                self.current_index = Some(self.items.len() - 1);
            }
        }
    }

    pub fn move_up(&mut self, idx: usize) {
        if idx == 0 || idx >= self.items.len() {
            return;
        }
        self.items.swap(idx, idx - 1);
        if self.current_index == Some(idx) {
            self.current_index = Some(idx - 1);
        } else if self.current_index == Some(idx - 1) {
            self.current_index = Some(idx);
        }
    }

    pub fn move_down(&mut self, idx: usize) {
        if idx + 1 >= self.items.len() {
            return;
        }
        self.items.swap(idx, idx + 1);
        if self.current_index == Some(idx) {
            self.current_index = Some(idx + 1);
        } else if self.current_index == Some(idx + 1) {
            self.current_index = Some(idx);
        }
    }

    pub fn current_track(&self) -> Option<&TrackMetadata> {
        self.current_index.and_then(|i| self.items.get(i))
    }

    pub fn next_track_preview(&self) -> Option<&TrackMetadata> {
        if self.items.is_empty() {
            return None;
        }
        let cur = self.current_index?;
        if cur + 1 < self.items.len() {
            self.items.get(cur + 1)
        } else if self.repeat {
            self.items.first()
        } else {
            None
        }
    }

    pub fn advance(&mut self) -> Option<&TrackMetadata> {
        if self.items.is_empty() {
            self.current_index = None;
            return None;
        }

        if self.shuffle && self.items.len() > 1 {
            let mut rng = rand::thread_rng();
            let cur = self.current_index.unwrap_or(0);
            let mut next = rng.gen_range(0..self.items.len());
            while next == cur {
                next = rng.gen_range(0..self.items.len());
            }
            self.current_index = Some(next);
            return self.current_track();
        }

        let next = match self.current_index {
            Some(cur) if cur + 1 < self.items.len() => Some(cur + 1),
            Some(_) if self.repeat => Some(0),
            None => Some(0),
            _ => None,
        };
        self.current_index = next;
        self.current_track()
    }

    pub fn previous(&mut self) -> Option<&TrackMetadata> {
        if self.items.is_empty() {
            self.current_index = None;
            return None;
        }
        let prev = match self.current_index {
            Some(cur) if cur > 0 => cur - 1,
            Some(_) if self.repeat => self.items.len() - 1,
            _ => 0,
        };
        self.current_index = Some(prev);
        self.current_track()
    }

    pub fn total_duration_secs(&self) -> u64 {
        self.items.iter().map(|t| t.duration_secs).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(name: &str, artist: &str, title: &str, secs: u64) -> TrackMetadata {
        TrackMetadata {
            path: PathBuf::from(format!("/music/{name}")),
            file_name: name.to_string(),
            title: title.to_string(),
            artist: artist.to_string(),
            album: String::new(),
            duration_secs: secs,
        }
    }

    #[test]
    fn fuzzy_search_matches_artist_and_title() {
        let lib = vec![
            track("01.mp3", "Rita Lee", "Mania de Voce", 255),
            track("02.mp3", "Skank", "Vou Deixar", 246),
            track("03.mp3", "Legiao Urbana", "Tempo Perdido", 302),
        ];
        let res = fuzzy_search(&lib, "mania rita");
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].artist, "Rita Lee");
    }

    #[test]
    fn playlist_queue_reorder_and_advance() {
        let mut q = PlaylistQueue::default();
        q.enqueue(track("01.mp3", "A", "One", 100));
        q.enqueue(track("02.mp3", "B", "Two", 200));
        assert_eq!(q.current_index, Some(0));
        assert_eq!(q.total_duration_secs(), 300);

        q.move_down(0);
        assert_eq!(q.current_index, Some(1));
        assert_eq!(q.items[0].title, "Two");

        let next = q.advance().unwrap();
        assert_eq!(next.title, "Two"); // repeat=true volta para índice 0
    }
}
