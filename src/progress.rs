//! How far a system upgrade is, read from what `xbps-install` writes. The first half of the bar is the download, in
//! bytes; the second half the installation, one step when a package is unpacked and one when it is done.

use crate::report::Item;

#[derive(Debug, PartialEq)]
pub struct Step {
    /// "download" or "install"
    pub phase: &'static str,
    /// The whole upgrade, from 0 to 1000
    pub permille: u32,
    /// Bytes while downloading, packages while installing
    pub done: u64,
    pub total: u64,
}

pub struct Tracker {
    /// `name-version` of each package to download, with its size
    sizes: Vec<(String, u64)>,
    download: u64,
    fetched: u64,
    unpacked: u64,
    finished: u64,
    packages: u64,
}

impl Tracker {
    pub fn new(items: &[Item], packages: usize) -> Self {
        let sizes: Vec<(String, u64)> =
            items.iter().filter_map(|i| Some((format!("{}-{}", i.name, i.new.as_ref()?), i.download?))).collect();
        let download = sizes.iter().map(|(_, size)| size).sum();
        Self { sizes, download, fetched: 0, unpacked: 0, finished: 0, packages: packages as u64 }
    }

    fn size(&self, file: &str) -> Option<u64> {
        // `name-version.arch.xbps`; signatures (`.sig2`) and indexes are not counted
        let pkgver = file.strip_suffix(".xbps")?.rsplit_once('.')?.0;
        self.sizes.iter().find(|(name, _)| name == pkgver).map(|(_, size)| *size)
    }

    fn downloading(&self, current: u64) -> Step {
        let done = (self.fetched + current).min(self.download);
        let permille = u32::try_from((done * 500).checked_div(self.download).unwrap_or(0)).unwrap_or(500);
        Step { phase: "download", permille, done, total: self.download }
    }

    fn installing(&self) -> Step {
        let steps = 2 * self.packages;
        let reached = (self.unpacked + self.finished).min(steps);
        let permille = 500 + u32::try_from((reached * 500).checked_div(steps).unwrap_or(0)).unwrap_or(500);
        Step { phase: "install", permille, done: self.finished.min(self.packages), total: self.packages }
    }

    /// The new position, when `line` moves it.
    pub fn read(&mut self, line: &str) -> Option<Step> {
        if line.ends_with(": unpacking ...") {
            self.unpacked += 1;
            return Some(self.installing());
        }
        if crate::apply::done(line).is_some() {
            self.finished += 1;
            return Some(self.installing());
        }
        let (file, rest) = line.split_once(": ")?;
        let size = self.size(file)?;
        if rest.contains(" [avg rate: ") {
            self.fetched += size;
            return Some(self.downloading(0));
        }
        // `[8956KB 24%] 427KB/s ETA: 00m18s`
        let percent: u64 = rest.strip_prefix('[')?.split_once("%]")?.0.rsplit_once(' ')?.1.parse().ok()?;
        Some(self.downloading(size * percent.min(100) / 100))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, new: &str, download: u64) -> Item {
        Item {
            name: name.into(),
            current: None,
            new: Some(new.into()),
            action: None,
            download: Some(download),
            disk_delta: None,
            homepage: None,
            reboot: false,
        }
    }

    #[test]
    fn follows_the_download_then_the_installation() {
        let items = [item("glibc", "2.41_1", 900), item("zlib", "1.4_1", 100)];
        let mut t = Tracker::new(&items, 2);
        let mut at = |line: &str| t.read(line).map(|s| (s.phase, s.permille, s.done));
        // Lines as xbps 0.60 writes them to a pipe
        assert_eq!(at("[*] Downloading packages"), None);
        assert_eq!(at("glibc-2.41_1.x86_64.xbps.sig2: 512B [avg rate: 16MB/s]"), None);
        assert_eq!(at("glibc-2.41_1.x86_64.xbps: [8956KB 50%] 427KB/s ETA: 00m18s"), Some(("download", 225, 450)));
        assert_eq!(at("glibc-2.41_1.x86_64.xbps: 8956KB [avg rate: 796KB/s]"), Some(("download", 450, 900)));
        assert_eq!(at("zlib-1.4_1.x86_64.xbps: 87KB [avg rate: 2191MB/s]"), Some(("download", 500, 1000)));
        assert_eq!(at("glibc-2.41_1: verifying RSA signature..."), None);
        assert_eq!(at("glibc-2.41_1: unpacking ..."), Some(("install", 625, 0)));
        assert_eq!(at("zlib-1.4_1: unpacking ..."), Some(("install", 750, 0)));
        assert_eq!(at("glibc-2.41_1: updated successfully."), Some(("install", 875, 1)));
        assert_eq!(at("zlib-1.4_1: installed successfully."), Some(("install", 1000, 2)));
    }
}
