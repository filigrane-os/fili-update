//! Restricted packages, built on the machine: `fili-restricted check` of the distribution knows them.

use crate::report::{Action, Item, Source};
use crate::{run, xbps};
use std::path::Path;
use std::process::Command;

/// `google-chrome 140.0_1 -> 141.0_1`
pub fn parse(text: &str) -> Vec<Item> {
    text.lines()
        .filter_map(|line| match line.split_whitespace().collect::<Vec<_>>()[..] {
            [name, current, "->", new] => Some(Item {
                name: name.to_owned(),
                current: Some(current.to_owned()),
                new: Some(new.to_owned()),
                action: Some(Action::Update),
                reboot: xbps::needs_reboot(name),
                ..Default::default()
            }),
            _ => None,
        })
        .collect()
}

pub fn check(tool: &Path, refresh: bool) -> Source {
    let mut source = Source::new("restricted");
    let mut command = Command::new(tool);
    command.arg("check").args(refresh.then_some("--refresh"));
    match run::output(&mut command) {
        Ok(text) => source.items = parse(&text),
        Err(e) => source.error = Some(e),
    }
    source
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_item_per_outdated_package() {
        let items = super::parse("google-chrome 140.0_1 -> 141.0_1\nsome warning\n");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].new.as_deref(), Some("141.0_1"));
    }
}
