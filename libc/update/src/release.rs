//! Releases from the GitHub API (`/repos/OWNER/REPO/releases/latest` and
//! `/releases`).

use crate::Version;
use crate::json::{self, Value};
use crate::manifest::{FILES, MANIFEST, SIGNATURE};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

pub const API_HOST: &str = "api.github.com";
pub const REPO: &str = "vovokakX/velora-os";

pub fn latest_path() -> String {
    format!("/repos/{}/releases/latest", REPO)
}

pub fn list_path() -> String {
    format!("/repos/{}/releases?per_page=30", REPO)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub tag: String,
    /// The release notes (Markdown).
    pub notes: String,
    pub assets: Vec<Asset>,
}

impl Release {
    pub fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name == name)
    }

    /// True when the release carries a signed update.
    pub fn has_update(&self) -> bool {
        FILES
            .iter()
            .chain([MANIFEST, SIGNATURE].iter())
            .all(|n| self.asset(n).is_some())
    }

    /// The notes for a terminal: the half in the language asked for
    /// (the notes are Russian, then `---`, then English), without
    /// Markdown heading marks.
    pub fn notes_text(&self, russian: bool) -> String {
        let (ru, en) = match self.notes.split_once("\n---") {
            Some((a, b)) => (a, b),
            None => (self.notes.as_str(), self.notes.as_str()),
        };
        let part = if russian { ru } else { en };
        let mut out = String::new();
        for l in part.lines() {
            let l = l.trim_end();
            let t = l.trim_start_matches('#').trim_start();
            if t.is_empty() && out.is_empty() {
                continue;
            }
            out += t;
            out.push('\n');
        }
        out.trim_end().to_string()
    }
}

fn from_value(v: &Value) -> Option<Release> {
    if v.get("draft").and_then(Value::bool) == Some(true)
        || v.get("prerelease").and_then(Value::bool) == Some(true)
    {
        return None;
    }
    let tag = v.get("tag_name")?.str()?.to_string();
    let version = Version::parse(&tag)?;
    let notes = v
        .get("body")
        .and_then(Value::str)
        .unwrap_or("")
        .replace("\r\n", "\n");
    let assets = v
        .get("assets")
        .map(Value::array)
        .unwrap_or(&[])
        .iter()
        .filter_map(|a| {
            Some(Asset {
                name: a.get("name")?.str()?.to_string(),
                url: a.get("browser_download_url")?.str()?.to_string(),
                size: a.get("size").and_then(Value::u64).unwrap_or(0),
            })
        })
        .collect();
    Some(Release {
        version,
        tag,
        notes,
        assets,
    })
}

/// One release (`/releases/latest`).
pub fn parse(text: &str) -> Option<Release> {
    from_value(&json::parse(text)?)
}

/// A list of releases (`/releases`), newest first; drafts, pre-releases
/// and tags that are not versions are left out.
pub fn parse_list(text: &str) -> Option<Vec<Release>> {
    let v = json::parse(text)?;
    let mut list: Vec<Release> = v.array().iter().filter_map(from_value).collect();
    list.sort_by_key(|a| core::cmp::Reverse(a.version));
    Some(list)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn sample_json(tag: &str, with_update: bool) -> String {
        let mut assets = String::from(
            r#"{"name": "velora.iso", "browser_download_url": "https://github.com/x/velora.iso", "size": 30000000}"#,
        );
        if with_update {
            for n in ["velora", "system.tar", MANIFEST, SIGNATURE] {
                assets += &format!(
                    r#", {{"name": "{n}", "browser_download_url": "https://github.com/vovokakX/velora-os/releases/download/{tag}/{n}", "size": 100}}"#
                );
            }
        }
        format!(
            r###"{{"tag_name": "{tag}", "draft": false, "prerelease": false, "body": "## Velora OS {tag}\r\n### Что нового\r\n- Обновление системы\r\n---\r\n### What's new\r\n- System updates", "assets": [{assets}]}}"###
        )
    }

    #[test]
    fn releases_are_read() {
        let r = parse(&sample_json("v0.17.0", true)).unwrap();
        assert_eq!(r.version, Version(0, 17, 0));
        assert!(r.has_update());
        assert_eq!(r.asset("velora").unwrap().size, 100);
        assert_eq!(
            r.notes_text(true),
            "Velora OS v0.17.0\nЧто нового\n- Обновление системы"
        );
        assert_eq!(r.notes_text(false), "What's new\n- System updates");
        let list = format!(
            "[{}, {}, {}]",
            sample_json("v0.16.0", false),
            sample_json("v0.18.0", true),
            sample_json("nightly", true)
        );
        let l = parse_list(&list).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].version, Version(0, 18, 0));
        assert!(!l[1].has_update());
    }
}
