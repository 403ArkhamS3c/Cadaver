//! Indicator engine: combines entropy, imports, strings and structural
//! anomalies into evidence-based observations (§5.2, §13 Evidence-Based
//! Analysis).
//!
//! IMPORTANT: an indicator is evidence, never a verdict. High entropy or a
//! suspicious API does not prove a file is malicious.

#![deny(clippy::arithmetic_side_effects)]

use crate::analysis::entropy::{shannon_entropy, HIGH_ENTROPY, VERY_HIGH_ENTROPY};
use crate::analysis::imports::ImportTable;
use crate::analysis::strings::{extract_all, ExtractedString};
use crate::pe::validate::{collect_anomalies, Anomaly};
use crate::pe::PeFile;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Indicator {
    pub id: String,
    pub severity: Severity,
    pub message: String,
    /// Technical evidence backing this observation.
    pub evidence: Vec<String>,
}

/// A known-suspicious API (imported by name). Presence is a *signal* only.
const SUSPICIOUS_APIS: &[(&str, &str)] = &[
    ("VirtualAllocEx", "remote process memory allocation"),
    ("WriteProcessMemory", "writing into another process"),
    ("CreateRemoteThread", "classic code-injection primitive"),
    ("NtCreateThreadEx", "thread creation in another process"),
    ("QueueUserAPC", "APC-based injection primitive"),
    ("SetWindowsHookEx", "keyboard/log hook installation"),
    ("InternetOpenUrlA", "direct network fetch (URL download)"),
    ("InternetOpenUrlW", "direct network fetch (URL download)"),
    ("URLDownloadToFileA", "file download to disk"),
    ("URLDownloadToFileW", "file download to disk"),
    ("WinExec", "legacy process execution"),
    ("ShellExecuteA", "process/document execution"),
    ("ShellExecuteW", "process/document execution"),
    ("CreateProcessA", "process creation"),
    ("CreateProcessW", "process creation"),
    ("IsDebuggerPresent", "anti-debugging check"),
    ("CheckRemoteDebuggerPresent", "anti-debugging check"),
    ("NtQueryInformationProcess", "anti-debugging / process introspection"),
    ("VirtualProtect", "memory protection change (packing/staging)"),
    ("VirtualProtectEx", "memory protection change in another process"),
    ("LoadLibraryA", "dynamic library loading"),
    ("LoadLibraryW", "dynamic library loading"),
    ("GetProcAddress", "dynamic API resolution"),
    ("CryptEncrypt", "encryption use"),
    ("CryptDecrypt", "decryption use"),
    ("AdjustTokenPrivileges", "privilege escalation"),
    ("OpenProcessToken", "token manipulation"),
    ("LookupPrivilegeValueA", "privilege lookup"),
    ("LookupPrivilegeValueW", "privilege lookup"),
];

/// APIs commonly seen in benign software but worth surfacing at info level.
const NOTABLE_APIS: &[&str] = &[
    "CreateFileA",
    "CreateFileW",
    "RegSetValueExA",
    "RegSetValueExW",
    "CreateServiceA",
    "CreateServiceW",
    "OpenSCManagerA",
    "OpenSCManagerW",
];

#[derive(Debug, Clone, Serialize)]
pub struct AnalysisReport {
    pub indicators: Vec<Indicator>,
    pub section_entropy: Vec<SectionEntropy>,
    pub imports: ImportTable,
    pub strings: Vec<StringSample>,
    pub anomalies: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SectionEntropy {
    pub name: String,
    pub size: usize,
    pub entropy: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StringSample {
    pub offset: usize,
    pub value: String,
    pub encoding: String,
}

/// Strings stored in a report are capped so a hostile 512 MiB file cannot
/// balloon memory; display bounded separately by the loader view.
const MAX_STRINGS_IN_REPORT: usize = 10_000;

/// Stage 4 (trace doc §5): extract strings and derive URL indicators.
/// Returns `(samples, indicators)`.
pub fn strings_stage(buf: &[u8]) -> (Vec<StringSample>, Vec<Indicator>) {
    let extracted = extract_all(buf);
    let strings: Vec<StringSample> = extracted
        .into_iter()
        .take(MAX_STRINGS_IN_REPORT)
        .map(|ExtractedString { offset, value, encoding }| StringSample {
            offset,
            value,
            encoding: encoding.name().to_string(),
        })
        .collect();

    let mut indicators = Vec::new();
    let urlish: Vec<String> = strings
        .iter()
        .filter(|s| {
            let v = s.value.to_lowercase();
            v.starts_with("http://") || v.starts_with("https://") || v.contains(".onion")
        })
        .map(|s| s.value.clone())
        .collect();
    if !urlish.is_empty() {
        indicators.push(Indicator {
            id: "strings.urls".into(),
            severity: Severity::Low,
            message: format!("{} embedded URL(s) found in the binary", urlish.len()),
            evidence: urlish,
        });
    }
    (strings, indicators)
}

/// Stage 5 (trace doc §5): entropy per section + high-entropy indicators.
/// Returns `(entropy_rows, indicators)`.
pub fn entropy_stage(
    buf: &[u8],
    pe: &PeFile,
    include_sections: bool,
) -> (Vec<SectionEntropy>, Vec<Indicator>) {
    let mut section_entropy = Vec::new();
    let mut indicators = Vec::new();
    if !include_sections {
        return (section_entropy, indicators);
    }
    for s in &pe.sections {
        if let Some(data) = crate::pe::validate::section_data(buf, s) {
            let e = shannon_entropy(data);
            section_entropy.push(SectionEntropy {
                name: s.name.clone(),
                size: data.len(),
                entropy: e,
            });
            if e >= VERY_HIGH_ENTROPY {
                indicators.push(Indicator {
                    id: "entropy.very_high".into(),
                    severity: Severity::Medium,
                    message: format!(
                        "section '{}' has very high entropy ({e:.2} bits/byte)",
                        s.name
                    ),
                    evidence: vec![format!("entropy={e:.3}, size={} bytes", data.len())],
                });
            } else if e >= HIGH_ENTROPY {
                indicators.push(Indicator {
                    id: "entropy.high".into(),
                    severity: Severity::Low,
                    message: format!(
                        "section '{}' has high entropy ({e:.2} bits/byte) — possible packing/encryption",
                        s.name
                    ),
                    evidence: vec![format!("entropy={e:.3}, size={} bytes", data.len())],
                });
            }
        }
    }
    (section_entropy, indicators)
}

/// Stage 3 (trace doc §5): import table + suspicious/notable API indicators.
/// Returns `(imports, indicators)`.
pub fn imports_stage(buf: &[u8], pe: &PeFile) -> (ImportTable, Vec<Indicator>) {
    let imports = parse_imports_safe(buf, pe);
    let mut indicators = Vec::new();

    let mut suspicious_found = Vec::new();
    for dll in &imports.dlls {
        for f in &dll.functions {
            for (api, why) in SUSPICIOUS_APIS {
                if f.eq_ignore_ascii_case(api) {
                    let dll_name = &dll.name;
                    suspicious_found.push(format!("{api} ({dll_name}) — {why}"));
                }
            }
        }
    }
    if !suspicious_found.is_empty() {
        let sev = if suspicious_found.len() >= 5 {
            Severity::High
        } else {
            Severity::Medium
        };
        indicators.push(Indicator {
            id: "imports.suspicious_apis".into(),
            severity: sev,
            message: format!(
                "{} imported API(s) commonly associated with injection, anti-analysis or download activity",
                suspicious_found.len()
            ),
            evidence: suspicious_found,
        });
    }

    let notable: Vec<String> = imports
        .dlls
        .iter()
        .flat_map(|d| d.functions.iter().map(|f| format!("{f} ({})", d.name)))
        .filter(|entry| {
            let name = entry.split(' ').next().unwrap_or("");
            NOTABLE_APIS.iter().any(|a| name.eq_ignore_ascii_case(a))
        })
        .collect();
    if !notable.is_empty() {
        indicators.push(Indicator {
            id: "imports.notable".into(),
            severity: Severity::Info,
            message: "notable system APIs imported".into(),
            evidence: notable,
        });
    }

    (imports, indicators)
}

/// Stage 6 (trace doc §5): structural anomalies + indicator.
/// Returns `(anomaly descriptions, indicators)`.
pub fn anomalies_stage(pe: &PeFile, buf: &[u8]) -> (Vec<String>, Vec<Indicator>) {
    let anomalies = collect_anomalies(pe, buf);
    let mut indicators = Vec::new();
    if !anomalies.is_empty() {
        let severity = if anomalies
            .iter()
            .any(|a| matches!(a, Anomaly::SectionOverlap { .. } | Anomaly::RawDataBeyondEof { .. }))
        {
            Severity::Medium
        } else {
            Severity::Low
        };
        indicators.push(Indicator {
            id: "structure.anomalies".into(),
            severity,
            message: format!("{} structural anomaly/anomalies detected", anomalies.len()),
            evidence: anomalies.iter().map(|a| format!("{a:?}")).collect(),
        });
    }
    (anomalies.iter().map(|a| format!("{a:?}")).collect(), indicators)
}

/// Stage 7 (trace doc §5/§6): correlate evidence across modules — the
/// "no imports at all" cross-module signal plus final severity ordering.
pub fn correlate_indicators(indicators: &mut Vec<Indicator>, imports: &ImportTable) {
    if imports.dlls.is_empty() && imports.warnings.is_empty() {
        indicators.push(Indicator {
            id: "imports.none".into(),
            severity: Severity::Info,
            message: "no imports found (packed, static, or malformed)".into(),
            evidence: vec![],
        });
    }
    indicators.sort_by_key(|ind| std::cmp::Reverse(severity_rank(&ind.severity)));
}

/// Compose all stages in pipeline order. Used by callers that do not need
/// per-stage events (report building, benchmarks, tests).
pub fn analyze(buf: &[u8], pe: &PeFile, include_sections: bool) -> AnalysisReport {
    let mut indicators = Vec::new();

    let (section_entropy, ind) = entropy_stage(buf, pe, include_sections);
    indicators.extend(ind);

    let (imports, ind) = imports_stage(buf, pe);
    indicators.extend(ind);

    let (strings, ind) = strings_stage(buf);
    indicators.extend(ind);

    let (anomalies, ind) = anomalies_stage(pe, buf);
    indicators.extend(ind);

    correlate_indicators(&mut indicators, &imports);

    AnalysisReport {
        indicators,
        section_entropy,
        imports,
        strings,
        anomalies,
    }
}

fn severity_rank(s: &Severity) -> u8 {
    match s {
        Severity::High => 3,
        Severity::Medium => 2,
        Severity::Low => 1,
        Severity::Info => 0,
    }
}

fn parse_imports_safe(buf: &[u8], pe: &PeFile) -> ImportTable {
    match crate::analysis::imports::parse_imports(buf, pe) {
        Ok(t) => t,
        Err(e) => ImportTable {
            dlls: vec![],
            warnings: vec![format!("import parse failed: {e}")],
        },
    }
}
