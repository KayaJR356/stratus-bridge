//! HidHide'ın kullandığı çoklu metin listesi ve liste düzenleme mantığı.
pub fn encode(list: &[String]) -> Vec<u16> {
    let mut v: Vec<u16> = list.iter().flat_map(|s| s.encode_utf16().chain([0])).collect();
    v.push(0);
    v
}

pub fn decode(buf: &[u16]) -> Vec<String> {
    buf.split(|c| *c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect()
}

/// Girdiyi listede var/yok hâline getirir; değişiklik gerekmiyorsa None.
pub fn with(list: &[String], item: &str, present: bool) -> Option<Vec<String>> {
    let same = |s: &String| s.to_lowercase() == item.to_lowercase();
    if list.iter().any(same) == present {
        return None;
    }
    let mut v: Vec<String> = list.iter().filter(|s| !same(s)).cloned().collect();
    if present {
        v.push(item.to_string());
    }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn l(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }
    #[test]
    fn round_trip() {
        for v in [l(&[]), l(&["a"]), l(&["HID\\X&1", "çğ"])] {
            assert_eq!(decode(&encode(&v)), v);
        }
        assert_eq!(encode(&l(&["a"])), [97, 0, 0]);
    }
    #[test]
    fn edits_keep_others() {
        let v = l(&["Başka", "HID\\A"]);
        assert_eq!(with(&v, "hid\\a", true), None);
        assert_eq!(with(&v, "hid\\a", false), Some(l(&["Başka"])));
        assert_eq!(with(&v, "HID\\B", true), Some(l(&["Başka", "HID\\A", "HID\\B"])));
        assert_eq!(with(&v, "yok", false), None);
    }
}
