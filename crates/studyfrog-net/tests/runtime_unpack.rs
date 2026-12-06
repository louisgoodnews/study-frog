//! Unpacking a runtime `.tar.bz2` archive (STORY-0325, DEC-0041): the top folder is dropped, and an entry that climbs
//! out of the destination or a damaged archive is refused.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use bzip2::Compression;
use bzip2::write::BzEncoder;
use studyfrog_net::runtime_unpack::unpack_archive;

/// A fresh directory under the system temp dir, unique to this test process and name.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("studyfrog-unpack-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Adds one entry: a regular file with `data`, or a directory when `data` is `None`. The name is written as given,
/// so a test can put `..` in it.
fn add(builder: &mut tar::Builder<Vec<u8>>, name: &str, data: Option<&[u8]>) {
    let body = data.unwrap_or(&[]);
    let mut header = tar::Header::new_gnu();
    header.set_size(body.len() as u64);
    header.set_mode(0o644);
    header.set_entry_type(if data.is_some() {
        tar::EntryType::Regular
    } else {
        tar::EntryType::Directory
    });
    let bytes = name.as_bytes();
    header.as_old_mut().name[..bytes.len()].copy_from_slice(bytes);
    header.set_cksum();
    builder.append(&header, body).unwrap();
}

/// Writes the archive built from `entries` to `path`, bzip2-compressed like the release archives.
fn write_archive(path: &Path, entries: &[(&str, Option<&[u8]>)]) {
    let mut builder = tar::Builder::new(Vec::new());
    for (name, data) in entries {
        add(&mut builder, name, *data);
    }
    let tar_bytes = builder.into_inner().unwrap();
    let mut enc = BzEncoder::new(Vec::new(), Compression::default());
    enc.write_all(&tar_bytes).unwrap();
    fs::write(path, enc.finish().unwrap()).unwrap();
}

#[test]
fn top_folder_is_dropped_and_contents_land_in_the_destination() {
    let dir = scratch("strip");
    let archive = dir.join("rt.tar.bz2");
    write_archive(
        &archive,
        &[
            ("top/", None),
            ("top/bin/", None),
            ("top/bin/tool", Some(b"run")),
            ("top/lib/x.dll", Some(b"dll")),
        ],
    );
    let dest = dir.join("rt");
    unpack_archive(&archive, &dest).unwrap();
    assert_eq!(fs::read(dest.join("bin").join("tool")).unwrap(), b"run");
    assert_eq!(fs::read(dest.join("lib").join("x.dll")).unwrap(), b"dll");
    assert!(
        !dest.join("top").exists(),
        "the top folder must not be kept"
    );
}

#[test]
fn an_entry_that_climbs_out_is_refused_and_nothing_escapes() {
    let dir = scratch("climb");
    let archive = dir.join("evil.tar.bz2");
    write_archive(&archive, &[("top/../escape.txt", Some(b"x"))]);
    let dest = dir.join("rt");
    let err = unpack_archive(&archive, &dest).unwrap_err();
    assert!(err.contains("unsafe path"), "{err}");
    assert!(!dir.join("escape.txt").exists());
    assert!(!dest.join("escape.txt").exists());
}

#[test]
fn a_damaged_archive_is_refused_with_a_sentence() {
    let dir = scratch("damaged");
    let archive = dir.join("bad.tar.bz2");
    fs::write(&archive, b"not a bzip2 stream at all").unwrap();
    let err = unpack_archive(&archive, &dir.join("rt")).unwrap_err();
    assert!(err.contains("damaged"), "{err}");
}

#[test]
fn a_missing_archive_names_its_path() {
    let dir = scratch("missing");
    let archive = dir.join("absent.tar.bz2");
    let err = unpack_archive(&archive, &dir.join("rt")).unwrap_err();
    assert!(err.contains("absent.tar.bz2"), "{err}");
}
