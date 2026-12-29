use crate::Result;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

const H: usize = 256;
const G: usize = 3 * H;
const OUTPUT: [&str; 74] = [
    "", "", "", "", "ɑ", "ɑ", "ɑ", "æ", "æ", "æ", "ə", "ʌ", "ʌ", "ɔ", "ɔ", "ɔ", "aʊ", "aʊ", "aʊ",
    "aɪ", "aɪ", "aɪ", "b", "tʃ", "d", "ð", "ɛ", "ɛ", "ɛ", "ɚ", "ɚ", "ɚ", "eɪ", "eɪ", "eɪ", "f",
    "ɡ", "h", "ɪ", "ɪ", "ɪ", "i", "i", "i", "dʒ", "k", "l", "m", "n", "ŋ", "oʊ", "oʊ", "oʊ", "ɔɪ",
    "ɔɪ", "ɔɪ", "p", "ɹ", "s", "ʃ", "t", "θ", "ʊ", "ʊ", "ʊ", "u", "u", "u", "u", "v", "w", "j",
    "z", "ʒ",
];

struct Cell {
    emb: Vec<f32>,
    wi: Vec<f32>,
    wh: Vec<f32>,
    bi: Vec<f32>,
    bh: Vec<f32>,
}
struct Model {
    enc: Cell,
    dec: Cell,
    w: Vec<f32>,
    bias: Vec<f32>,
    cache: Mutex<HashMap<String, String>>,
}

fn take(data: &mut &[u8], n: usize) -> Result<Vec<f32>> {
    let bytes = data.split_off(..4 * n).ok_or("truncated gru.bin")?;
    let values: Vec<_> = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect();
    if values.iter().any(|x| !x.is_finite()) {
        return Err("invalid weight in gru.bin".into());
    }
    Ok(values)
}
fn load() -> Result<Model> {
    parse(embedded!(has_gru, "gru.bin")?)
}
fn parse(bytes: &[u8]) -> Result<Model> {
    let mut data = bytes
        .strip_prefix(b"PFGRU001")
        .ok_or("invalid gru.bin header")?;
    let mut cell = |n| -> Result<Cell> {
        Ok(Cell {
            emb: take(&mut data, n * H)?,
            wi: take(&mut data, H * G)?,
            wh: take(&mut data, H * G)?,
            bi: take(&mut data, G)?,
            bh: take(&mut data, G)?,
        })
    };
    let model = Model {
        enc: cell(29)?,
        dec: cell(74)?,
        w: take(&mut data, 74 * H)?,
        bias: take(&mut data, 74)?,
        cache: Mutex::default(),
    };
    if !data.is_empty() {
        return Err("trailing data in gru.bin".into());
    }
    Ok(model)
}

// The converter transposes weights so an input value scales a contiguous row.
fn affine<const N: usize>(x: &[f32], w: &[f32], bias: &[f32]) -> [f32; N] {
    let mut y = [0.0; N];
    for (&v, row) in x.iter().zip(w.as_chunks::<N>().0) {
        for (out, &a) in y.iter_mut().zip(row) {
            *out += v * a
        }
    }
    for (out, b) in y.iter_mut().zip(bias) {
        *out += b
    }
    y
}
impl Cell {
    fn step(&self, id: usize, h: &mut [f32; H]) {
        let x = affine::<G>(&self.emb[id * H..(id + 1) * H], &self.wi, &self.bi);
        let old = affine::<G>(h, &self.wh, &self.bh);
        let gate = |i: usize| 1.0 / (1.0 + (-(x[i] + old[i])).exp());
        for i in 0..H {
            let r = gate(i);
            let z = gate(H + i);
            let n = (x[2 * H + i] + r * old[2 * H + i]).tanh();
            h[i] = (1.0 - z) * n + z * h[i];
        }
    }
}
pub fn predict(word: &str) -> Result<String> {
    static MODEL: OnceLock<Result<Model>> = OnceLock::new();
    let m = MODEL.get_or_init(load).as_ref().map_err(Clone::clone)?;
    let cache = || m.cache.lock().map_err(|_| "GRU cache unavailable");
    if let Some(value) = cache()?.get(word) {
        return Ok(value.clone());
    }
    let mut h = [0.0; H];
    for b in word.bytes() {
        let id = if b.is_ascii_lowercase() {
            usize::from(b - b'a') + 3
        } else {
            1
        };
        m.enc.step(id, &mut h);
    }
    m.enc.step(2, &mut h);
    let mut id = 2;
    let mut result = String::new();
    for _ in 0..20 {
        m.dec.step(id, &mut h);
        let logits = affine::<74>(&h, &m.w, &m.bias);
        id = 0;
        for i in 1..74 {
            if logits[i] > logits[id] {
                id = i
            }
        }
        if id == 3 {
            break;
        }
        result.push_str(OUTPUT[id]);
    }
    if word.len() <= 128 {
        let mut map = cache()?;
        if map.len() >= 8192 {
            map.clear()
        }
        map.insert(word.into(), result.clone());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_model() {
        assert!(parse(b"bad").is_err());
        assert!(parse(b"PFGRU001").is_err());
        let mut nan = &f32::NAN.to_le_bytes()[..];
        assert!(take(&mut nan, 1).is_err());
    }
}
