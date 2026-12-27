//! Packages are built here, in temp folders, from programs on this PC (and,
//! for the ignored test, from a released package).

use super::*;

struct TestDir(PathBuf);

impl TestDir {
    fn new(name: &str) -> TestDir {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("nm-{name}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        TestDir(dir)
    }

    fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |crc, &byte| {
        (0..8).fold(crc ^ u32::from(byte), |c, _| (c >> 1) ^ (0xEDB8_8320 & (c & 1).wrapping_neg()))
    })
}

/// A zip with stored (uncompressed) entries.
fn zip(path: &Path, entries: &[(&str, &[u8])]) {
    let (mut out, mut directory) = (Vec::new(), Vec::new());
    for (name, data) in entries {
        let offset = out.len() as u32;
        let mut common = Vec::new();
        for field in [20u16, 0, 0, 0, 0x21] {
            common.extend(field.to_le_bytes());
        }
        for field in [crc32(data), data.len() as u32, data.len() as u32] {
            common.extend(field.to_le_bytes());
        }
        common.extend((name.len() as u16).to_le_bytes());
        common.extend(0u16.to_le_bytes());

        out.extend(0x0403_4b50u32.to_le_bytes());
        out.extend(&common);
        out.extend(name.as_bytes());
        out.extend(*data);

        directory.extend(0x0201_4b50u32.to_le_bytes());
        directory.extend(20u16.to_le_bytes());
        directory.extend(&common);
        directory.extend([0u8; 10]); // comment, disk, attributes
        directory.extend(offset.to_le_bytes());
        directory.extend(name.as_bytes());
    }
    let (at, size, count) = (out.len() as u32, directory.len() as u32, entries.len() as u16);
    out.extend(directory);
    out.extend(0x0605_4b50u32.to_le_bytes());
    for field in [0, 0, count, count] {
        out.extend(field.to_le_bytes());
    }
    out.extend(size.to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    std::fs::write(path, out).unwrap();
}

fn nuspec(id: &str, version: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><package><metadata><id>{id}</id><version>{version}</version><channel>win</channel><mainExe>network-monitor.exe</mainExe></metadata></package>"#
    )
    .into_bytes()
}

/// Checks a package of these `lib/app` files against an offer of 0.1.12.
fn judge(id: &str, version: &str, running: &str, files: &[(&str, &[u8])]) -> Result<(), Refused> {
    let dir = TestDir::new("trust");
    let package = dir.file("p.nupkg", "");
    let manifest = nuspec(id, version);
    let mut entries: Vec<(&str, &[u8])> = vec![("NetworkMonitor.nuspec", &manifest)];
    entries.extend_from_slice(files);
    zip(&package, &entries);
    let scratch = Scratch::new().unwrap();
    check(&package, "0.1.12", running, &scratch).map(|_| ())
}

fn refused(result: Result<(), Refused>, why: &str) {
    let got = result.expect_err(why);
    assert!(got.contains(why), "wanted {why:?}, got {got:?}");
}

/// Signed by Microsoft, with the signature inside the file.
fn microsofts() -> Vec<u8> {
    let root = std::env::var("ProgramW6432").ok().filter(|r| Path::new(r).join("dotnet").exists());
    let root = root.unwrap_or_else(|| r"C:\Program Files".into());
    std::fs::read(Path::new(&root).join(r"dotnet\dotnet.exe")).expect("dotnet.exe, for a Microsoft signature")
}

fn flipped(program: &[u8]) -> Vec<u8> {
    let mut out = program.to_vec();
    let at = out.len() / 3;
    out[at] ^= 1;
    out
}

#[test]
fn what_is_not_ours_is_refused() {
    let unsigned = std::fs::read(std::env::current_exe().unwrap()).unwrap();
    let microsoft = microsofts();
    let one = |data: &[u8]| judge(PACKAGE_ID, "0.1.12", "0.1.11", &[("lib/app/network-monitor.exe", data)]);
    refused(one(&unsigned), "0x800B0100"); // no signature
    refused(one(&microsoft), "signed by \"Microsoft Corporation\"");
    refused(one(&flipped(&microsoft)), "0x80096010"); // bad digest
    refused(one(b"MZ not a program"), "signature not accepted");
    // A program under another name, or a library, is checked too.
    for name in ["lib/app/notes.txt", "lib/app/x.dll", "setup.ico"] {
        refused(judge(PACKAGE_ID, "0.1.12", "0.1.11", &[(name, &unsigned)]), "signature not accepted");
    }
}

#[test]
fn entries_that_reach_elsewhere_are_refused() {
    for name in [
        "lib/app/../../Startup/a.bat",
        "lib/app/sub/a.exe",
        "lib\\app\\a.exe",
        "x/lib/y/a.bat",
        "lib/other/a.bat",
        "../a",
        "/a",
        "c:/a",
        "lib/app/network-monitor.exe.local",
        "lib/app/a.dll.__symlink",
        "lib/app/a.exe.manifest",
        "lib/app/a.exe.",
    ] {
        refused(judge(PACKAGE_ID, "0.1.12", "0.1.11", &[(name, b"x")]), "unexpected entry");
    }
    for name in ["lib/app/sq.version", "[Content_Types].xml", "_rels/.rels", "setup.ico", "NetworkMonitor.nuspec"] {
        assert!(safe_name(name), "{name}");
    }
    refused(judge(PACKAGE_ID, "0.1.12", "0.1.11", &[("lib/app/sq.version", &nuspec(PACKAGE_ID, "9.0.0"))]), "disagree");
    refused(judge(PACKAGE_ID, "0.1.12", "0.1.11", &[("b.nuspec", &nuspec(PACKAGE_ID, "9.0.0"))]), "one manifest");
}

#[test]
fn the_manifest_must_be_the_one_offered() {
    refused(judge("OtherApp", "0.1.12", "0.1.11", &[]), "package id");
    refused(judge(PACKAGE_ID, "0.1.13", "0.1.11", &[]), "offered 0.1.12");
    refused(judge(PACKAGE_ID, "0.1.12", "0.1.12", &[]), "not newer");
    refused(judge(PACKAGE_ID, "0.1.12", "0.1.13-local.1", &[]), "not newer");
    // Past the version rule, on to the programs.
    refused(judge(PACKAGE_ID, "0.1.12", "0.1.12-local.1", &[]), "is missing");
    refused(judge(PACKAGE_ID, "0.1.12", "0.1.11", &[]), "network-monitor.exe is missing");
    let dir = TestDir::new("trust-junk");
    let junk = dir.file("p.nupkg", "not a zip");
    refused(check(&junk, "0.1.12", "0.1.11", &Scratch::new().unwrap()).map(|_| ()), "unreadable package");
}

#[test]
fn the_checked_package_cannot_be_changed() {
    let dir = TestDir::new("trust-held");
    let path = dir.file("p.nupkg", "x");
    let held = hold(&path).unwrap();
    assert!(std::fs::write(&path, "y").is_err());
    assert!(std::fs::rename(&path, dir.0.join("q")).is_err());
    assert!(std::fs::remove_file(&path).is_err());
    assert!(std::fs::read(&path).is_ok());
    drop(held);
}

#[test]
fn two_entries_that_differ_only_in_case_are_refused() {
    let both: [(&str, &[u8]); 2] = [("lib/app/a.txt", b"x"), ("lib/app/A.txt", b"y")];
    refused(judge(PACKAGE_ID, "0.1.12", "0.1.11", &both), "twice");
}

/// `NM_PACKAGE` is a released `*-full.nupkg`, `NM_VERSION` its version.
#[test]
#[ignore = "needs a released package"]
fn a_released_package_is_ours() {
    let package = PathBuf::from(std::env::var("NM_PACKAGE").unwrap());
    let version = std::env::var("NM_VERSION").unwrap();
    let scratch = Scratch::new().unwrap();
    let passed = check(&package, &version, "0.0.1", &scratch).unwrap();
    assert!(passed.updater.is_some());
}
