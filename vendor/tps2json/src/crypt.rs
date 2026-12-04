//! Legacy TopSpeed file encryption (Clarion `OWNER` attribute).
//!
//! The algorithm was reverse-engineered by E. Hooijmeijer in tps-parse
//! (`nl.cad.tpsparse.decrypt.Key`, Apache-2.0); the same algorithm is
//! implemented by TpsParser (C#) and topspeed (Dart). This is an
//! independent Rust implementation, checked against the key words and
//! header block published in TpsParser's tests.
//!
//! The file is encrypted in independent 64-byte blocks of sixteen
//! little-endian words. Only decryption is used by this tool.

pub struct Key {
    words: [u32; 16],
}

impl Key {
    /// Derives the key for an owner password. The password bytes are taken
    /// as given (Clarion passwords are ANSI; pass Windows-1252 bytes).
    pub fn new(password: &[u8]) -> Key {
        let mut pw = password.to_vec();
        pw.push(0);
        let mut block = [0u8; 64];
        for t in 0..64usize {
            block[(t * 0x11) & 0x3f] = (t as u8).wrapping_add(pw[(t + 1) % pw.len()]);
        }
        let mut words = [0u32; 16];
        for (i, w) in words.iter_mut().enumerate() {
            *w = u32::from_le_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        let mut k = Key { words };
        k.shuffle();
        k.shuffle();
        k
    }

    fn shuffle(&mut self) {
        let w = &mut self.words;
        for t in 0..16 {
            let a = w[t];
            let pos_b = (a & 0x0f) as usize;
            let b = w[pos_b];
            w[pos_b] = a.wrapping_add(a & b);
            w[t] = (a | b).wrapping_add(a);
        }
    }

    #[cfg(test)]
    pub fn word(&self, i: usize) -> u32 {
        self.words[i]
    }

    /// Decrypts one 64-byte block in place.
    pub fn decrypt64(&self, block: &mut [u8]) {
        debug_assert_eq!(block.len(), 64);
        let get = |b: &[u8], i: usize| {
            u32::from_le_bytes([b[i * 4], b[i * 4 + 1], b[i * 4 + 2], b[i * 4 + 3]])
        };
        let set = |b: &mut [u8], i: usize, v: u32| {
            b[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
        };
        for t in (0..16).rev() {
            let k = self.words[t];
            let pos_b = (k & 0x0f) as usize;
            let not_k = !k;
            let d1 = get(block, t).wrapping_sub(k);
            let d2 = get(block, pos_b).wrapping_sub(k);
            set(block, t, (d1 & k) | (d2 & not_k));
            set(block, pos_b, (d2 & k) | (d1 & not_k));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unhex(s: &str) -> Vec<u8> {
        s.split_whitespace()
            .map(|h| u8::from_str_radix(h, 16).unwrap())
            .collect()
    }

    // Vectors from TpsParser's TestKey.cs (MIT).
    #[test]
    fn key_words() {
        let k = Key::new(b"a");
        assert_eq!(k.word(0), 0x7052a480);
        assert_eq!(k.word(1), 0x68dd1890);
        assert_eq!(k.word(2), 0xf1ab48a0);
        assert_eq!(k.word(3), 0x48dcf8a0);
    }

    #[test]
    fn decrypt_block() {
        let mut enc = unhex(
            "BC DC 5C 92 90 BC DF B8 B0 5B AF BB A5 F8 30 C5 05 AE FF D0 F0 BF F7 C2 E0 DC FC 57 F7 BF FB 93 \
             A8 54 DA C0 70 6D AD AA 30 E9 BD FA D0 7A FD D4 DD FF FE E1 50 F9 FE C1 E0 D3 77 E3 F5 7A BF F1",
        );
        let plain = unhex(
            "00 00 00 00 00 02 00 c2 05 00 00 c2 05 00 74 4f 70 53 00 00 00 00 1a 25 07 00 00 00 05 00 00 00 \
             00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 05 00 00 00 0c 00 00 00",
        );
        Key::new(b"a").decrypt64(&mut enc);
        assert_eq!(enc, plain);
    }
}
