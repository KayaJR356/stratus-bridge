//! GitHub sürüm bilgisini okur ve karşılaştırır. Ağ ve dosya işi yoktur.
use crate::i18n::tr;
pub const REPO: &str = "KayaJR356/stratus-bridge";
pub const ASSET: &str = "stratus-bridge.exe";
pub const MAX_SIZE: u64 = 64 << 20;
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// Programın içine gömülü sürüm işareti. Yanlışlıkla eski dosya yüklenmiş bir sürüm
/// böyle yakalanır; yoksa program durmadan kendini güncellemeye çalışırdı.
#[used]
pub static MARK: &str = concat!("STRATUS-BRIDGE-SURUM=", env!("CARGO_PKG_VERSION"), ";");

pub type Version = (u32, u32, u32);

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub tag: String,
    pub version: Version,
    pub size: u64,
    pub sha256: String,
}

impl Release {
    pub fn name(&self) -> String {
        let (a, b, c) = self.version;
        format!("{a}.{b}.{c}")
    }
    /// İndirme yolu yanıttan alınmaz, hep kendi depomuza göre kurulur.
    pub fn path(&self) -> String {
        format!("/{REPO}/releases/download/{}/{ASSET}", self.tag)
    }
    pub fn marked_in(&self, data: &[u8]) -> bool {
        let m = format!("STRATUS-BRIDGE-SURUM={};", self.name());
        data.starts_with(b"MZ") && data.windows(m.len()).any(|w| w == m.as_bytes())
    }
}

/// Yalnızca "1.2.3" veya "v1.2.3"
pub fn version(s: &str) -> Option<Version> {
    let p: Vec<&str> = s.strip_prefix('v').unwrap_or(s).split('.').collect();
    let n = |i: usize| p[i].bytes().all(|b| b.is_ascii_digit()).then(|| p[i].parse::<u32>().ok()).flatten();
    (p.len() == 3).then(|| Some((n(0)?, n(1)?, n(2)?))).flatten()
}

/// Ok(None): daha yeni sürüm yok
pub fn parse(json: &[u8], current: &str) -> Result<Option<Release>, &'static str> {
    const BAD: &str = "Sürüm bilgisi okunamadı.";
    let v: serde_json::Value = serde_json::from_slice(json).map_err(|_| tr(BAD))?;
    let tag = v["tag_name"].as_str().ok_or(tr(BAD))?;
    let new = version(tag).ok_or(tr(BAD))?;
    if new <= version(current).ok_or(tr(BAD))? {
        return Ok(None);
    }
    let a = v["assets"].as_array().and_then(|l| l.iter().find(|a| a["name"] == ASSET && a["state"] == "uploaded")).ok_or(tr("Yeni sürümün dosyası henüz yüklenmemiş."))?;
    let size = a["size"].as_u64().filter(|s| (1..=MAX_SIZE).contains(s)).ok_or(tr(BAD))?;
    let sha = a["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()));
    let sha256 = sha.ok_or(tr("Yeni sürümün doğrulama bilgisi yok."))?.to_lowercase();
    Ok(Some(Release { tag: tag.into(), version: new, size, sha256 }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn json(tag: &str, name: &str, digest: &str) -> Vec<u8> {
        format!(r#"{{"tag_name":"{tag}","assets":[{{"name":"{name}","state":"uploaded","size":10,"digest":{digest}}}]}}"#).into_bytes()
    }
    #[test]
    fn versions() {
        assert_eq!(version("v1.20.3"), Some((1, 20, 3)));
        assert!(version("v0.10.0") > version("0.9.9"));
        for b in ["", "1.2", "v1.2.3-beta", "1.2.3/../x", "vv1.2.3", "1.+2.3", "1..3"] {
            assert_eq!(version(b), None, "{b}");
        }
    }
    #[test]
    fn releases() {
        let d = format!("\"sha256:{}\"", "AB".repeat(32));
        let r = parse(&json("v0.5.0", ASSET, &d), "0.4.0").unwrap().unwrap();
        assert_eq!((r.name().as_str(), r.sha256.as_str()), ("0.5.0", "ab".repeat(32).as_str()));
        assert_eq!(r.path(), "/KayaJR356/stratus-bridge/releases/download/v0.5.0/stratus-bridge.exe");
        assert_eq!(parse(&json("v0.4.0", ASSET, &d), "0.4.0"), Ok(None));
        assert_eq!(parse(&json("v0.3.9", ASSET, &d), "0.4.0"), Ok(None));
        assert!(parse(&json("v0.5.0", "baska.exe", &d), "0.4.0").is_err());
        assert!(parse(&json("v0.5.0", ASSET, "null"), "0.4.0").is_err());
        assert!(parse(b"<html>", "0.4.0").is_err());
    }
    #[test]
    fn mark() {
        let r = Release { tag: "v0.5.0".into(), version: (0, 5, 0), size: 1, sha256: String::new() };
        assert!(r.marked_in(b"MZ..STRATUS-BRIDGE-SURUM=0.5.0;.."));
        assert!(!r.marked_in(b"MZ..STRATUS-BRIDGE-SURUM=0.4.0;.."));
        assert!(!r.marked_in(b"xxSTRATUS-BRIDGE-SURUM=0.5.0;"));
    }
}
