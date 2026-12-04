use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5,
    0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
    0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
    0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3,
    0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5,
    0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub struct SHA256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buffer_len: usize,
    total_len: u64,
}

impl Default for SHA256 {
    fn default() -> Self {
        Self::new()
    }
}

impl SHA256 {
    pub const HASH_SIZE: usize = 32;
    pub const BLOCK_SIZE: usize = 64;
    const FILE_BUFFER_SIZE: usize = 64 * 1024;

    pub fn new() -> Self {
        Self {
            state: [
                0x6a09e667,
                0xbb67ae85,
                0x3c6ef372,
                0xa54ff53a,
                0x510e527f,
                0x9b05688c,
                0x1f83d9ab,
                0x5be0cd19,
            ],
            buffer: [0; 64],
            buffer_len: 0,
            total_len: 0,
        }
    }

    pub fn update(&mut self, data: impl AsRef<[u8]>) {
        let mut data = data.as_ref();

        self.total_len = self.total_len
            .wrapping_add(data.len() as u64);

        if self.buffer_len > 0 {
            let remaining = 64 - self.buffer_len;
            let count = remaining.min(data.len());

            self.buffer[self.buffer_len..self.buffer_len + count]
                .copy_from_slice(&data[..count]);

            self.buffer_len += count;
            data = &data[count..];

            if self.buffer_len == 64 {
                let block = self.buffer;
                self.compress(&block);
                self.buffer_len = 0;
            } else {
                return;
            }
        }

        while data.len() >= 64 {
            let block: &[u8; 64] = data[..64]
                .try_into()
                .unwrap();

            self.compress(block);
            data = &data[64..];
        }

        self.buffer[..data.len()].copy_from_slice(data);
        self.buffer_len = data.len();
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let bit_len = self.total_len.wrapping_mul(8);

        self.buffer[self.buffer_len] = 0x80;
        self.buffer_len += 1;

        if self.buffer_len > 56 {
            self.buffer[self.buffer_len..].fill(0);

            let block = self.buffer;
            self.compress(&block);

            self.buffer = [0; 64];
            self.buffer_len = 0;
        }

        self.buffer[self.buffer_len..56].fill(0);
        self.buffer[56..64]
            .copy_from_slice(&bit_len.to_be_bytes());

        let block = self.buffer;
        self.compress(&block);

        let mut result = [0u8; 32];

        for (chunk, word) in result
            .chunks_exact_mut(4)
            .zip(self.state)
        {
            chunk.copy_from_slice(&word.to_be_bytes());
        }

        result
    }

    pub fn finalize_hex(self) -> String {
        Self::to_hex(&self.finalize())
    }

    pub fn hash(data: impl AsRef<[u8]>) -> [u8; 32] {
        let mut hasher = Self::new();
        hasher.update(data);
        hasher.finalize()
    }

    pub fn hash_hex(data: impl AsRef<[u8]>) -> String {
        Self::to_hex(&Self::hash(data))
    }

    pub fn hash_reader(
        mut reader: impl Read,
    ) -> io::Result<[u8; 32]> {
        let mut hasher = Self::new();
        let mut buffer = [0u8; Self::FILE_BUFFER_SIZE];

        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => hasher.update(&buffer[..n]),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {
                    continue;
                }
                Err(e) => return Err(e),
            }
        }

        Ok(hasher.finalize())
    }

    pub fn hash_file(
        path: impl AsRef<Path>,
    ) -> io::Result<[u8; 32]> {
        Self::hash_reader(File::open(path)?)
    }

    pub fn hash_file_hex(
        path: impl AsRef<Path>,
    ) -> io::Result<String> {
        Ok(Self::to_hex(&Self::hash_file(path)?))
    }

    pub fn to_hex(hash: &[u8; 32]) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";

        let mut result = String::with_capacity(64);

        for &byte in hash {
            result.push(HEX[(byte >> 4) as usize] as char);
            result.push(HEX[(byte & 0x0f) as usize] as char);
        }

        result
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];

        for i in 0..16 {
            let offset = i * 4;

            w[i] = u32::from_be_bytes(
                block[offset..offset + 4]
                    .try_into()
                    .unwrap(),
            );
        }

        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7)
                ^ w[i - 15].rotate_right(18)
                ^ (w[i - 15] >> 3);

            let s1 = w[i - 2].rotate_right(17)
                ^ w[i - 2].rotate_right(19)
                ^ (w[i - 2] >> 10);

            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d,
        mut e, mut f, mut g, mut h] = self.state;

        for i in 0..64 {
            let s1 = e.rotate_right(6)
                ^ e.rotate_right(11)
                ^ e.rotate_right(25);

            let ch = (e & f) ^ (!e & g);

            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);

            let s0 = a.rotate_right(2)
                ^ a.rotate_right(13)
                ^ a.rotate_right(22);

            let maj = (a & b) ^ (a & c) ^ (b & c);

            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        for (state, value) in self.state
            .iter_mut()
            .zip([a, b, c, d, e, f, g, h])
        {
            *state = state.wrapping_add(value);
        }
    }
}
