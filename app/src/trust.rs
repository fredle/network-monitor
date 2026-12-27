//! Is a downloaded package really ours? The hashes velopack checks come from
//! the same server as the package, so before anything is applied every program
//! in it must carry a good Authenticode signature of FBL Consulting Ltd.
//!
//! We sign with Azure Trusted Signing: the certificate changes every few days,
//! so nothing is pinned to one. What stays is the publisher's own EKU and the
//! subject's organisation. Ported from Browser Picker (crates/settings/src/trust.rs).

use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io::Read;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use velopack::bundle::{Manifest, load_bundle_from_file, read_manifest_from_string};
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::Security::Cryptography::{
    CERT_CONTEXT, CERT_NAME_ATTR_TYPE, CTL_USAGE, CertGetEnhancedKeyUsage, CertGetNameStringW, szOID_ORGANIZATION_NAME,
};
use windows::Win32::Security::WinTrust::*;
use windows::Win32::Storage::FileSystem::{
    FILE_SHARE_READ, GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

const PACKAGE_ID: &str = "NetworkMonitor";
const MAIN_EXE: &str = "network-monitor.exe";
const PROGRAMS: [&str; 1] = [MAIN_EXE];
/// Trusted Signing's mark for our verified identity, the same on every one of
/// its short-lived certificates.
const PUBLISHER_EKU: &str = "1.3.6.1.4.1.311.97.228425703.659679680.429247846.432092332";
const ORGANISATION: &str = "FBL Consulting Ltd";

/// Why a package was refused. For tests and logs, not for people.
pub type Refused = String;

/// A folder of our own for one check, removed afterwards.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> std::io::Result<Scratch> {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("network-monitor-update-{}-{nanos}", std::process::id()));
        std::fs::create_dir(&dir)?; // never one that is already there
        Ok(Scratch(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A package that passed. Keep it until the updater has been started: while it
/// lives, nobody can write to, rename or delete the package.
pub struct Passed {
    pub _held: File,
    /// The package's own updater, checked like the rest.
    pub updater: Option<PathBuf>,
}

/// Opens for reading, letting others only read.
fn hold(path: &Path) -> Result<File, Refused> {
    OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ.0)
        .open(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))
}

struct Program {
    /// Name under `lib/app/`, if it is one of the app's files.
    name: Option<String>,
    extracted: PathBuf,
}

struct Inside {
    manifest: Manifest,
    programs: Vec<Program>,
    updater: Option<PathBuf>,
}

/// Whether the entry is one a package of ours could hold. Nothing may be
/// written outside the app's folder, and nothing may redirect what it loads.
fn safe_name(name: &str) -> bool {
    let plain = !name.contains(['\\', ':', '\0'])
        && name.strip_suffix('/').unwrap_or(name).split('/').all(|p| !p.is_empty() && !p.ends_with(['.', ' ']));
    let lower = name.to_ascii_lowercase();
    let in_lib = !lower.contains("lib/") || lower.strip_prefix("lib/app/").is_some_and(|f| !f.contains('/'));
    let redirects = [".__symlink", ".local", ".manifest"].iter().any(|end| lower.ends_with(end));
    plain && in_lib && !redirects
}

/// Unpacks the package into `scratch` and checks every program in it.
fn inspect(package: &Path, scratch: &Path) -> Result<Inside, Refused> {
    let bad = |e: velopack::Error| format!("unreadable package: {e}");
    let mut bundle = load_bundle_from_file(package).map_err(bad)?;
    // The updater reads these same entries, with this same library.
    let names = bundle.get_file_names().map_err(bad)?;
    if names.iter().filter(|n| n.ends_with(".nuspec")).count() != 1 {
        return Err("not exactly one manifest".into());
    }
    let manifest = bundle.read_manifest().map_err(bad)?;
    let mut programs = Vec::new();
    let mut updater = None;
    let mut seen = std::collections::HashSet::new();
    for (index, name) in names.iter().enumerate() {
        // Windows does not tell names apart by case: one of two would go unchecked.
        if !seen.insert(name.to_ascii_lowercase()) {
            return Err(format!("entry {name:?} twice"));
        }
        if !safe_name(name) {
            return Err(format!("unexpected entry {name:?}"));
        }
        if name.ends_with('/') {
            continue;
        }
        let lower = name.to_ascii_lowercase();
        let kind = [".exe", ".dll"].into_iter().find(|k| lower.ends_with(k));
        let extracted = scratch.join(format!("{index}{}", kind.unwrap_or(".bin")));
        bundle.extract_zip_idx_to_path(index, &extracted).map_err(bad)?;
        let mut file = hold(&extracted)?;
        if lower == "lib/app/sq.version" {
            let mut text = String::new();
            file.read_to_string(&mut text).map_err(|e| format!("unreadable sq.version: {e}"))?;
            let other = read_manifest_from_string(&text).map_err(bad)?;
            if (&other.id, &other.version, &other.main_exe) != (&manifest.id, &manifest.version, &manifest.main_exe) {
                return Err("two manifests that disagree".into());
            }
            continue;
        }
        let mut start = [0u8; 2];
        let is_program = kind.is_some() || (file.read(&mut start).is_ok_and(|n| n == 2) && &start == b"MZ");
        if !is_program {
            continue;
        }
        signed_by_us(&extracted, &file).map_err(|why| format!("{name}: {why}"))?;
        // The one the updater takes is the first of that name.
        if updater.is_none() && name.ends_with("Squirrel.exe") {
            updater = Some(extracted.clone());
        }
        programs.push(Program { name: lower.starts_with("lib/app/").then(|| lower["lib/app/".len()..].to_owned()), extracted });
    }
    Ok(Inside { manifest, programs, updater })
}

/// The whole check, on the very file that will be applied. `offered` is the
/// version the feed promised, `running` the one installed.
pub fn check(package: &Path, offered: &str, running: &str, scratch: &Scratch) -> Result<Passed, Refused> {
    let held = hold(package)?;
    let inside = inspect(package, &scratch.0)?;
    if inside.manifest.id != PACKAGE_ID {
        return Err(format!("package id {:?}", inside.manifest.id));
    }
    if !inside.manifest.main_exe.eq_ignore_ascii_case(MAIN_EXE) {
        return Err(format!("main program {:?}", inside.manifest.main_exe));
    }
    let version = inside.manifest.version.to_string();
    if version != offered {
        return Err(format!("version {version}, offered {offered}"));
    }
    let new = numbers(&version);
    // A release also follows its own pre-release (0.2.0-local.1), as velopack
    // has it when it offers the update.
    let old = numbers(running);
    if new < old || (new == old && !(running.contains('-') && !version.contains('-'))) {
        return Err(format!("version {version} is not newer than {running}"));
    }
    for wanted in PROGRAMS {
        let program = inside.programs.iter().find(|p| p.name.as_deref() == Some(wanted));
        let program = program.ok_or_else(|| format!("{wanted} is missing"))?;
        // The manifest is not signed, the program is: this stops an old,
        // genuine release being passed off as the new one.
        let own = file_version(&program.extracted);
        if own != Some(new) {
            return Err(format!("{wanted} is version {own:?}, not {version}"));
        }
    }
    Ok(Passed { _held: held, updater: inside.updater })
}

pub(crate) fn numbers(version: &str) -> [u64; 3] {
    let mut out = [0; 3];
    for (slot, part) in out.iter_mut().zip(version.split(['.', '-', '+', ' '])) {
        *slot = part.parse().unwrap_or(0);
    }
    out
}

/// The version in the program's resources.
fn file_version(path: &Path) -> Option<[u64; 3]> {
    let path = HSTRING::from(path.as_os_str());
    unsafe {
        let size = GetFileVersionInfoSizeW(&path, None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(&path, None, size, data.as_mut_ptr().cast()).ok()?;
        let mut info: *mut c_void = std::ptr::null_mut();
        let mut length = 0;
        let found = VerQueryValueW(data.as_ptr().cast(), w!("\\"), &mut info, &mut length);
        if !found.as_bool() || (length as usize) < size_of::<VS_FIXEDFILEINFO>() {
            return None;
        }
        let info = info.cast::<VS_FIXEDFILEINFO>().read_unaligned();
        let (high, low) = (info.dwFileVersionMS, info.dwFileVersionLS);
        Some([u64::from(high >> 16), u64::from(high & 0xffff), u64::from(low >> 16)])
    }
}

/// `WinVerifyTrust` could not ask whether the certificate was revoked.
const REVOCATION_UNKNOWN: [u32; 3] = [0x8009_2012, 0x8009_2013, 0x800B_010E];

/// A good, timestamped signature from a trusted chain, and it is ours.
///
/// Revocation is checked. If it cannot be asked (offline, or the CRL server is
/// down) the file is judged without it, so a good update never gets stuck; a
/// certificate known to be revoked is refused either way.
fn signed_by_us(path: &Path, file: &File) -> Result<(), Refused> {
    match verify(path, file, true) {
        Err((code, _)) if REVOCATION_UNKNOWN.contains(&code) => verify(path, file, false),
        other => other,
    }
    .map_err(|(_, why)| why)
}

fn verify(path: &Path, file: &File, revocation: bool) -> Result<(), (u32, Refused)> {
    let path = HSTRING::from(path.as_os_str());
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(path.as_ptr()),
        hFile: HANDLE(file.as_raw_handle()),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: if revocation { WTD_REVOKE_WHOLECHAIN } else { WTD_REVOKE_NONE },
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut info },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: if revocation { WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT } else { WTD_CACHE_ONLY_URL_RETRIEVAL },
        pwszURLReference: PWSTR::null(),
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let window = HWND(-1isize as *mut c_void); // no one to ask
    unsafe {
        let status = WinVerifyTrust(window, &mut action, (&raw mut data).cast());
        let result = if status == 0 {
            signer(data.hWVTStateData).map_err(|why| (0, why))
        } else {
            Err((status as u32, format!("signature not accepted (0x{:08X})", status as u32)))
        };
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(window, &mut action, (&raw mut data).cast());
        result
    }
}

/// Who signed what `WinVerifyTrust` has just accepted.
unsafe fn signer(state: HANDLE) -> Result<(), Refused> {
    unsafe {
        let provider = WTHelperProvDataFromStateData(state);
        if provider.is_null() {
            return Err("no signature details".into());
        }
        let signer = WTHelperGetProvSignerFromChain(provider, 0, false, 0);
        if signer.is_null() {
            return Err("no signer".into());
        }
        // Without one the signature dies with its three-day certificate.
        if (*signer).csCounterSigners == 0 || (*(*signer).pasCounterSigners).dwError != 0 {
            return Err("no good timestamp".into());
        }
        let leaf = WTHelperGetProvCertFromChain(signer, 0);
        if leaf.is_null() || (*leaf).pCert.is_null() {
            return Err("no certificate".into());
        }
        let cert = (*leaf).pCert;
        let organisation = organisation(cert);
        if organisation != ORGANISATION {
            return Err(format!("signed by {organisation:?}"));
        }
        if !has_eku(cert, PUBLISHER_EKU) {
            return Err("not signed with our publisher identity".into());
        }
        Ok(())
    }
}

unsafe fn organisation(cert: *const CERT_CONTEXT) -> String {
    let mut name = [0u16; 256];
    let kind = Some(szOID_ORGANIZATION_NAME.0.cast::<c_void>());
    let length = unsafe { CertGetNameStringW(cert, CERT_NAME_ATTR_TYPE, 0, kind, Some(&mut name)) };
    String::from_utf16_lossy(&name[..(length as usize).saturating_sub(1)])
}

unsafe fn has_eku(cert: *const CERT_CONTEXT, wanted: &str) -> bool {
    unsafe {
        let mut bytes = 0;
        if CertGetEnhancedKeyUsage(cert, 0, None, &mut bytes).is_err() || (bytes as usize) < size_of::<CTL_USAGE>() {
            return false;
        }
        let mut buffer = vec![0u64; (bytes as usize).div_ceil(8)]; // aligned
        let usage = buffer.as_mut_ptr().cast::<CTL_USAGE>();
        if CertGetEnhancedKeyUsage(cert, 0, Some(usage), &mut bytes).is_err() {
            return false;
        }
        (0..(*usage).cUsageIdentifier as usize).any(|i| {
            let id = *(*usage).rgpszUsageIdentifier.add(i);
            !id.is_null() && id.to_string().is_ok_and(|id| id == wanted)
        })
    }
}

#[cfg(test)]
mod tests;
