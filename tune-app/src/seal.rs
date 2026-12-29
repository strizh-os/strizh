//! What is ours: files signed with one of our keys. The list of the catalogue and the updates come this way.
use serde_json::Value;

/// The everyday key, then the reserve one, which is kept away from any computer.
/// Once something signed by the reserve key has come, the everyday key counts as stolen and is not taken any more.
pub const KEYS: [&str; 2] = ["9d35e869ec663da33d7af27139513cf7d44c1431b8347587733f6f6b94726814", "5b4df4d23a180eeef724795dfd30e47e1973cba265e32c1db2a0b5747a603745"];

/// Which key signed it and its serial number: what comes later has to be greater.
pub type Age = (usize, u64);

fn unhex(s: &str) -> Option<Vec<u8>> {
    let s = s.trim().as_bytes();
    if s.len() % 2 != 0 { return None; }
    s.chunks(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok()).collect()
}

/// What is inside, if it is ours and not older than `least`. `kind` keeps one sort of file from passing for another.
pub fn open(data: &[u8], signature: &str, keys: &[&str], kind: Option<&str>, least: Age) -> Option<(Age, Value)> {
    use ed25519_compact::{PublicKey, Signature};
    let signature = Signature::from_slice(&unhex(signature)?).ok()?;
    let key = keys.iter().position(|k| unhex(k).and_then(|k| PublicKey::from_slice(&k).ok()).is_some_and(|k| k.verify(data, &signature).is_ok()))?;
    let v: Value = serde_json::from_slice(data).ok()?;
    let age = (key, v["serial"].as_u64()?);
    (v["kind"].as_str() == kind && age >= least).then_some((age, v))
}

/// «1.2.10» as numbers, so that it comes after «1.2.9».
pub fn version(s: &str) -> Vec<u32> { s.trim().split('.').map(|n| n.parse().unwrap_or(0)).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    fn pair(n: u8) -> (ed25519_compact::KeyPair, String) { let p = ed25519_compact::KeyPair::from_seed(ed25519_compact::Seed::new([n; 32])); let k = hex(&*p.pk); (p, k) }
    fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
    #[test]
    fn only_ours_and_not_older() {
        let (p, k) = pair(7);
        let (data, keys) = (br#"{"format":1,"serial":5}"#, [k.as_str()]);
        let sig = hex(&*p.sk.sign(data, None));
        assert!(open(data, &sig, &keys, None, (0, 5)).is_some());
        assert!(open(data, &sig, &keys, None, (0, 6)).is_none());
        assert!(open(data, &sig, &keys, Some("system"), (0, 0)).is_none(), "a list is not an update");
        assert!(open(br#"{"format":1,"serial":6}"#, &sig, &keys, None, (0, 5)).is_none());
        assert!(open(data, &sig, &KEYS, None, (0, 5)).is_none());
        assert!(open(data, "zz", &keys, None, (0, 5)).is_none());
    }
    #[test]
    fn the_reserve_key_ends_the_stolen_one() {
        let ((a, ka), (b, kb)) = (pair(1), pair(2));
        let keys = [ka.as_str(), kb.as_str()];
        // The thief has made the number as large as it goes.
        let (bad, good) = (format!(r#"{{"serial":{}}}"#, u64::MAX), r#"{"serial":1}"#);
        let (bad_sig, good_sig) = (hex(&*a.sk.sign(&bad, None)), hex(&*b.sk.sign(good, None)));
        let (age, _) = open(bad.as_bytes(), &bad_sig, &keys, None, (0, 0)).unwrap();
        let (age, _) = open(good.as_bytes(), &good_sig, &keys, None, age).unwrap();
        assert!(open(bad.as_bytes(), &bad_sig, &keys, None, age).is_none());
    }
    #[test]
    fn versions_count_as_numbers() { assert!(version("1.2.10") > version("1.2.9") && version("1.3") > version("1.2.9") && version("1.0") == version("1.0\r\n")); }
}
