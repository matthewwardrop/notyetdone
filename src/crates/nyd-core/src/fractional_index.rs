use crate::CoreError;

const ALPHABET: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const MID_IDX: usize = 31; // 'V'

fn char_to_index(c: u8) -> Result<usize, CoreError> {
    ALPHABET
        .iter()
        .position(|&b| b == c)
        .ok_or_else(|| CoreError::InvalidFractionalIndex(format!("invalid character: {}", c as char)))
}

/// Generates a lexicographical fractional index strictly between `prev` and `next`
/// using the base-62 alphabet `0-9A-Za-z` (ASCII byte order).
///
/// Invariant:
/// - If `prev` is `Some(p)` and `next` is `Some(n)` with `p < n`, returns `k` such that `p < k < n`.
/// - Trailing `'0'` characters are avoided so there is always room before any generated key.
pub fn fractional_index_between(
    prev: Option<&str>,
    next: Option<&str>,
) -> Result<String, CoreError> {
    let prev = prev.map(|s| s.trim_end_matches('0'));
    let next = next.map(|s| s.trim_end_matches('0'));

    if let (Some(p), Some(n)) = (prev, next) {
        if p >= n {
            return Err(CoreError::InvalidFractionalIndex(format!(
                "prev ({p}) must be strictly less than next ({n})"
            )));
        }
    }

    match (prev, next) {
        (None, None) => Ok((ALPHABET[MID_IDX] as char).to_string()),
        (Some(p), None) => increment_key(p),
        (None, Some(n)) => decrement_key(n),
        (Some(p), Some(n)) => midpoint_key(p, n),
    }
}

fn increment_key(p: &str) -> Result<String, CoreError> {
    if p.is_empty() {
        return Ok((ALPHABET[MID_IDX] as char).to_string());
    }
    let bytes = p.as_bytes();
    let last_idx = char_to_index(bytes[bytes.len() - 1])?;
    if last_idx + 1 < ALPHABET.len() {
        let mut out = p[..p.len() - 1].to_string();
        out.push(ALPHABET[last_idx + 1] as char);
        Ok(out)
    } else {
        let mut out = p.to_string();
        out.push(ALPHABET[MID_IDX] as char);
        Ok(out)
    }
}

fn decrement_key(n: &str) -> Result<String, CoreError> {
    if n.is_empty() {
        return Err(CoreError::InvalidFractionalIndex(
            "cannot decrement empty key".into(),
        ));
    }
    let bytes = n.as_bytes();
    let mut out = String::with_capacity(n.len() + 2);
    for (i, &b) in bytes.iter().enumerate() {
        let idx = char_to_index(b)?;
        if idx > 1 {
            out.push(ALPHABET[idx / 2] as char);
            return Ok(out);
        } else if idx == 1 {
            out.push('0');
            if i + 1 == bytes.len() {
                out.push(ALPHABET[MID_IDX] as char);
                return Ok(out);
            }
        } else {
            out.push('0');
        }
    }
    out.push(ALPHABET[MID_IDX] as char);
    Ok(out)
}

fn midpoint_key(p: &str, n: &str) -> Result<String, CoreError> {
    let p_bytes = p.as_bytes();
    let n_bytes = n.as_bytes();
    let max_len = p_bytes.len().max(n_bytes.len());
    let mut out = String::with_capacity(max_len + 2);

    for i in 0..max_len {
        let p_idx = if i < p_bytes.len() {
            char_to_index(p_bytes[i])?
        } else {
            0
        };
        let n_idx = if i < n_bytes.len() {
            char_to_index(n_bytes[i])?
        } else {
            ALPHABET.len()
        };

        if p_idx == n_idx {
            out.push(ALPHABET[p_idx] as char);
            continue;
        }

        if n_idx - p_idx > 1 {
            let mid = (p_idx + n_idx) / 2;
            out.push(ALPHABET[mid] as char);
            return Ok(out);
        } else {
            // Adjacent digits at position i: emit p_idx and find a suffix strictly greater than p[i+1..]
            out.push(ALPHABET[p_idx] as char);
            let p_suffix = if i + 1 < p_bytes.len() {
                &p[i + 1..]
            } else {
                ""
            };
            let suffix = suffix_after(p_suffix)?;
            out.push_str(&suffix);
            return Ok(out);
        }
    }

    out.push(ALPHABET[MID_IDX] as char);
    Ok(out)
}

fn suffix_after(p_suffix: &str) -> Result<String, CoreError> {
    if p_suffix.is_empty() {
        return Ok((ALPHABET[MID_IDX] as char).to_string());
    }
    let bytes = p_suffix.as_bytes();
    let mut out = String::with_capacity(bytes.len() + 2);
    for (i, &b) in bytes.iter().enumerate() {
        let idx = char_to_index(b)?;
        if idx + 1 < ALPHABET.len() {
            let mid = (idx + ALPHABET.len()) / 2;
            let chosen = if mid > idx { mid } else { idx + 1 };
            out.push(ALPHABET[chosen] as char);
            return Ok(out);
        } else {
            out.push(b as char);
            if i + 1 == bytes.len() {
                out.push(ALPHABET[MID_IDX] as char);
                return Ok(out);
            }
        }
    }
    out.push(ALPHABET[MID_IDX] as char);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fractional_index_basic_progression() {
        let k1 = fractional_index_between(None, None).unwrap();
        let k2 = fractional_index_between(Some(&k1), None).unwrap();
        let k0 = fractional_index_between(None, Some(&k1)).unwrap();
        let k_mid = fractional_index_between(Some(&k1), Some(&k2)).unwrap();

        assert!(k0 < k1, "{k0} < {k1}");
        assert!(k1 < k_mid, "{k1} < {k_mid}");
        assert!(k_mid < k2, "{k_mid} < {k2}");
    }

    #[test]
    fn test_repeated_insertions_in_same_gap() {
        let mut keys = vec![
            fractional_index_between(None, None).unwrap(),
        ];
        keys.push(fractional_index_between(Some(&keys[0]), None).unwrap());

        // Insert 50 items repeatedly between keys[0] and keys[1]
        for _ in 0..50 {
            let mid = fractional_index_between(Some(&keys[0]), Some(&keys[1])).unwrap();
            assert!(keys[0] < mid && mid < keys[1], "{} < {} < {}", keys[0], mid, keys[1]);
            keys.insert(1, mid);
        }

        // Also insert 25 items repeatedly at the very front
        for _ in 0..25 {
            let front = fractional_index_between(None, Some(&keys[0])).unwrap();
            assert!(front < keys[0], "{} < {}", front, keys[0]);
            keys.insert(0, front);
        }

        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted);
    }
}
