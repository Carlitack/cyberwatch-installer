//! What an IPA needs, read before anything is signed: a clear answer in a second
//! instead of an installation error several minutes later.
use std::{
    fs::File,
    io::{Read, Seek},
    path::Path,
};

use plist::{Dictionary, Value};
use serde::Serialize;
use zip::ZipArchive;

use crate::error::AppError;

const HEADERS: u64 = 256 * 1024;
const MAX_INFO: u64 = 4 * 1024 * 1024;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IpaInfo {
    name: String,
    version: String,
    minimum_os: Option<String>,
    /// UIDeviceFamily: 1 iPhone, 2 iPad.
    families: Vec<u64>,
    has_watch: bool,
    /// Still carries App Store protection: it can never run once re-signed.
    encrypted: bool,
}

#[tauri::command]
pub async fn inspect_ipa(path: String) -> Result<IpaInfo, AppError> {
    tokio::task::spawn_blocking(move || {
        let file = File::open(Path::new(&path)).ok()?;
        read(file)
    })
    .await
    .ok()
    .flatten()
    .ok_or_else(|| AppError::Misc("err.ipa_invalid".into()))
}

fn read(file: impl Read + Seek) -> Option<IpaInfo> {
    let mut archive = ZipArchive::new(file).ok()?;
    let names: Vec<String> = archive.file_names().map(str::to_owned).collect();
    let mut apps = names.iter().filter_map(|name| {
        let app = name.strip_suffix("/Info.plist")?;
        let folder = app.strip_prefix("Payload/")?;
        (folder.ends_with(".app") && !folder.contains('/')).then_some(app)
    });
    let app = apps.next()?;
    if apps.next().is_some() {
        return None;
    }
    let mut bytes = Vec::new();
    archive
        .by_name(&format!("{app}/Info.plist"))
        .ok()?
        .take(MAX_INFO)
        .read_to_end(&mut bytes)
        .ok()?;
    let info: Dictionary = plist::from_bytes(&bytes).ok()?;
    let text = |key: &str| {
        info.get(key)
            .and_then(Value::as_string)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    let encrypted = text("CFBundleExecutable").is_some_and(|name| {
        archive
            .by_name(&format!("{app}/{name}"))
            .is_ok_and(|entry| is_encrypted(entry).unwrap_or(false))
    });
    let watch = format!("{app}/Watch/");
    Some(IpaInfo {
        name: text("CFBundleDisplayName")
            .or_else(|| text("CFBundleName"))
            .unwrap_or_default(),
        version: text("CFBundleShortVersionString").unwrap_or_default(),
        minimum_os: text("MinimumOSVersion"),
        families: info
            .get("UIDeviceFamily")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(Value::as_unsigned_integer)
                    .collect()
            })
            .unwrap_or_default(),
        has_watch: names.iter().any(|name| {
            name.strip_prefix(&watch)
                .and_then(|rest| rest.strip_suffix(".app/Info.plist"))
                .is_some_and(|name| !name.contains('/'))
        }),
        encrypted,
    })
}

/// Looks for LC_ENCRYPTION_INFO with a non-zero cryptid in the first architecture.
fn is_encrypted(mut executable: impl Read) -> Option<bool> {
    let mut head = Vec::new();
    executable
        .by_ref()
        .take(HEADERS)
        .read_to_end(&mut head)
        .ok()?;
    let big = |data: &[u8], at: usize| {
        Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?))
    };
    if big(&head, 0)? == 0xCAFE_BABE {
        let offset = u64::from(big(&head, 16)?);
        let read = head.len() as u64;
        if offset < read {
            head.drain(..offset as usize);
        } else {
            std::io::copy(
                &mut executable.by_ref().take(offset - read),
                &mut std::io::sink(),
            )
            .ok()?;
            head.clear();
        }
        let missing = HEADERS.saturating_sub(head.len() as u64);
        executable.take(missing).read_to_end(&mut head).ok()?;
    }
    let word = |at: usize| {
        Some(u32::from_le_bytes(
            head.get(at..at.checked_add(4)?)?.try_into().ok()?,
        ))
    };
    let mut at = match word(0)? {
        0xFEED_FACF => 32,
        0xFEED_FACE => 28,
        _ => return None,
    };
    for _ in 0..word(16)? {
        let size = word(at + 4)? as usize;
        if matches!(word(at)?, 0x21 | 0x2C) {
            return Some(word(at + 16)? != 0);
        }
        if size < 8 {
            return None;
        }
        at = at.checked_add(size)?;
    }
    Some(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};
    use zip::{ZipWriter, write::SimpleFileOptions};

    fn macho(cryptid: u32) -> Vec<u8> {
        let mut words = vec![0xFEED_FACF, 0x0100_000C, 0, 2, 2, 48, 0, 0];
        words.extend([0x1B, 24, 0, 0, 0, 0]); // LC_UUID
        words.extend([0x2C, 24, 0x4000, 0x4000, cryptid, 0]);
        words.into_iter().flat_map(u32::to_le_bytes).collect()
    }

    fn fat(slice: &[u8], offset: u32) -> Vec<u8> {
        let mut data: Vec<u8> = [0xCAFE_BABE, 1, 0x0100_000C, 0, offset, slice.len() as u32, 14]
            .into_iter()
            .flat_map(u32::to_be_bytes)
            .collect();
        data.resize(offset as usize, 0);
        data.extend(slice);
        data
    }

    fn ipa(files: &[(&str, &[u8])]) -> Cursor<Vec<u8>> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, data) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap()
    }

    const INFO: &[u8] = br#"<?xml version="1.0"?><plist version="1.0"><dict>
<key>CFBundleName</key><string>Demo</string><key>CFBundleExecutable</key><string>Demo</string>
<key>CFBundleShortVersionString</key><string>2.1</string><key>MinimumOSVersion</key><string>16.4</string>
<key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array></dict></plist>"#;

    #[test]
    fn protection_is_found_in_thin_and_fat_executables() {
        for cryptid in [0, 1] {
            let thin = macho(cryptid);
            let expected = Some(cryptid == 1);
            assert_eq!(is_encrypted(Cursor::new(&thin)), expected);
            assert_eq!(is_encrypted(Cursor::new(fat(&thin, 0x4000))), expected);
            assert_eq!(is_encrypted(Cursor::new(fat(&thin, 0x80000))), expected);
        }
        assert_eq!(is_encrypted(Cursor::new(b"not a program")), None);
    }

    #[test]
    fn reads_what_the_app_needs() {
        let info = read(ipa(&[
            ("Payload/Demo.app/Info.plist", INFO),
            ("Payload/Demo.app/Demo", &macho(1)),
            ("Payload/Demo.app/Watch/W.app/Info.plist", INFO),
        ]))
        .unwrap();
        assert_eq!(
            info,
            IpaInfo {
                name: "Demo".into(),
                version: "2.1".into(),
                minimum_os: Some("16.4".into()),
                families: vec![1, 2],
                has_watch: true,
                encrypted: true,
            }
        );
    }

    #[test]
    fn a_plain_app_has_no_watch_part_and_other_files_are_refused() {
        let info = read(ipa(&[("Payload/Demo.app/Info.plist", INFO)])).unwrap();
        assert!(!info.has_watch && !info.encrypted);
        assert!(read(ipa(&[("readme.txt", b"x")])).is_none());
        assert!(read(Cursor::new(b"not a zip".to_vec())).is_none());
    }
}
