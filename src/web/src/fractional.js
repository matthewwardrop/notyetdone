/**
 * Fractional indexing utility compatible with taskdb_core::fractional_index.
 * Generates lexicographically ordered keys using the base-62 alphabet.
 */

const ALPHABET = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const MID_IDX = 31; // 'V'

function charToIndex(c) {
  const idx = ALPHABET.indexOf(c);
  if (idx === -1) throw new Error(`Invalid fractional index char: ${c}`);
  return idx;
}

export function fractionalIndexBetween(prev = null, next = null) {
  let p = prev ? prev.replace(/0+$/, '') : null;
  let n = next ? next.replace(/0+$/, '') : null;

  if (p && n && p >= n) {
    return p + ALPHABET[MID_IDX];
  }

  if (!p && !n) {
    return ALPHABET[MID_IDX];
  }
  if (p && !n) {
    return incrementKey(p);
  }
  if (!p && n) {
    return decrementKey(n);
  }
  return midpointKey(p, n);
}

function incrementKey(p) {
  if (!p) return ALPHABET[MID_IDX];
  const lastIdx = charToIndex(p[p.length - 1]);
  if (lastIdx + 1 < ALPHABET.length) {
    return p.slice(0, -1) + ALPHABET[lastIdx + 1];
  }
  return p + ALPHABET[MID_IDX];
}

function decrementKey(n) {
  if (!n) return ALPHABET[MID_IDX];
  let out = '';
  for (let i = 0; i < n.length; i++) {
    const idx = charToIndex(n[i]);
    if (idx > 1) {
      out += ALPHABET[Math.floor(idx / 2)];
      return out;
    } else if (idx === 1) {
      out += '0';
      if (i + 1 === n.length) {
        out += ALPHABET[MID_IDX];
        return out;
      }
    } else {
      out += '0';
    }
  }
  out += ALPHABET[MID_IDX];
  return out;
}

function midpointKey(p, n) {
  const maxLen = Math.max(p.length, n.length);
  let out = '';

  for (let i = 0; i < maxLen; i++) {
    const pIdx = i < p.length ? charToIndex(p[i]) : 0;
    const nIdx = i < n.length ? charToIndex(n[i]) : ALPHABET.length;

    if (pIdx === nIdx) {
      out += ALPHABET[pIdx];
      continue;
    }

    if (nIdx - pIdx > 1) {
      const mid = Math.floor((pIdx + nIdx) / 2);
      out += ALPHABET[mid];
      return out;
    } else {
      out += ALPHABET[pIdx];
      const pSuffix = i + 1 < p.length ? p.slice(i + 1) : '';
      return out + incrementKey(pSuffix);
    }
  }
  return out + ALPHABET[MID_IDX];
}
