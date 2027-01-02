//! Neural English G2P for words the dictionary does not hold.
//!
//! # Why a model
//!
//! `segment_oov` can only glue together pieces that are themselves in the
//! dictionary, so a name it has never seen comes out as a string of unrelated
//! fragments: "tiktok" as "ti k tok", "openai" as "op nai". A small
//! character-level transformer trained on the dictionary's own English
//! pronunciations learns the spelling rules instead, and reads an unseen word
//! in the same phoneme style as the entries around it.
//!
//! # The model
//!
//! An encoder–decoder `nn.Transformer` (d_model 256, 4 heads, 3 + 3 pre-norm
//! layers, ReLU feed-forward of 1024), about 5.6 M parameters. Input is the
//! lowercase spelling, one token per letter; output is the phoneme string, one
//! token per character, decoded greedily. Greedy decoding has no sampling, so
//! the same word always gives the same phonemes.
//!
//! Trained on 222 k words of CMUdict and SCOWL with the dictionary's own
//! phonemes, minus 1 079 entries whose final consonants disagree in voicing
//! ("faith's" -> "-θz"), it gets 6.0 % of unseen dictionary words wrong (1.8 %
//! of phonemes), and about 10 % of unseen names.
//!
//! # File format (`en_g2p.bin`, little-endian)
//!
//! ```text
//! "SEAN"  u32 version=1  u32 d_model  u32 layers  u32 heads  u32 ffn
//!         u32 max_pos    u32 n_graphemes          u32 n_phonemes
//! n_graphemes × (u8 len, utf-8)      ids 3.. in this order
//! n_phonemes  × (u8 len, utf-8)      ids 3.. in this order
//! u32 n_tensors
//! n_tensors × (u8 len, name, u32 rows, u32 cols, u8 dtype, data)
//!     dtype 0: rows·cols f32
//!     dtype 1: rows f32 scales, then rows·cols i8 (per-row symmetric)
//! ```
//!
//! Ids 0, 1 and 2 are padding, start and end. Weights are dequantized to f32
//! once, at load.

use std::collections::HashMap;
use std::fs;
use std::io;

const BOS: usize = 1;
const EOS: usize = 2;
/// Longest phoneme string the decoder may produce. The longest training
/// target is well under this; a run that hits it is treated as a failure.
const MAX_OUT: usize = 40;
/// Longest word the model takes. Training words were at most 24 letters;
/// longer ones are glued compounds the dictionary split handles better.
const MAX_IN: usize = 24;

struct Lin {
    w: Vec<f32>,
    b: Vec<f32>,
    out: usize,
    inp: usize,
}

impl Lin {
    fn apply(&self, x: &[f32]) -> Vec<f32> {
        let mut y = self.b.clone();
        for (o, yo) in y.iter_mut().enumerate() {
            *yo += dot(&self.w[o * self.inp..(o + 1) * self.inp], x);
        }
        y
    }

    /// Rows `r0..r1` of the weight only, as a separate projection. Used to
    /// split PyTorch's packed `in_proj` into query, key and value.
    fn rows(&self, r0: usize, r1: usize) -> Lin {
        Lin {
            w: self.w[r0 * self.inp..r1 * self.inp].to_vec(),
            b: self.b[r0..r1].to_vec(),
            out: r1 - r0,
            inp: self.inp,
        }
    }
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    // Four accumulators let the compiler vectorise the loop.
    let mut s = [0f32; 4];
    let chunks = a.len() / 4;
    for i in 0..chunks {
        for k in 0..4 {
            s[k] += a[i * 4 + k] * b[i * 4 + k];
        }
    }
    let mut t = s[0] + s[1] + s[2] + s[3];
    for i in chunks * 4..a.len() {
        t += a[i] * b[i];
    }
    t
}

struct Norm {
    g: Vec<f32>,
    b: Vec<f32>,
}

impl Norm {
    fn apply(&self, x: &[f32]) -> Vec<f32> {
        let n = x.len() as f32;
        let mean = x.iter().sum::<f32>() / n;
        let var = x.iter().map(|v: &f32| (v - mean) * (v - mean)).sum::<f32>() / n;
        let inv = 1.0 / (var + 1e-5).sqrt();
        x.iter().zip(&self.g).zip(&self.b).map(|((v, g), b)| (v - mean) * inv * g + b).collect()
    }
}

struct Attn {
    q: Lin,
    k: Lin,
    v: Lin,
    o: Lin,
}

struct FeedForward {
    l1: Lin,
    l2: Lin,
}

impl FeedForward {
    fn apply(&self, x: &[f32]) -> Vec<f32> {
        let mut h = self.l1.apply(x);
        for v in h.iter_mut() {
            if *v < 0.0 { *v = 0.0; }
        }
        self.l2.apply(&h)
    }
}

struct EncLayer {
    n1: Norm,
    sa: Attn,
    n2: Norm,
    ff: FeedForward,
}

struct DecLayer {
    n1: Norm,
    sa: Attn,
    n2: Norm,
    ca: Attn,
    n3: Norm,
    ff: FeedForward,
}

pub struct NeuralG2P {
    d: usize,
    heads: usize,
    max_pos: usize,
    graphemes: HashMap<char, usize>,
    phonemes: Vec<String>,
    src_emb: Vec<f32>,
    tgt_emb: Vec<f32>,
    pos_emb: Vec<f32>,
    enc: Vec<EncLayer>,
    enc_norm: Norm,
    dec: Vec<DecLayer>,
    dec_norm: Norm,
    out: Lin,
}

fn bad(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("en_g2p.bin: {}", msg))
}

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> io::Result<&'a [u8]> {
        if self.pos + n > self.buf.len() {
            return Err(bad("truncated"));
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    fn u8(&mut self) -> io::Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn str(&mut self) -> io::Result<String> {
        let n = self.u8()? as usize;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| bad("bad utf-8"))
    }
    fn f32s(&mut self, n: usize) -> io::Result<Vec<f32>> {
        Ok(self.take(n * 4)?.chunks_exact(4).map(|c: &[u8]| f32::from_le_bytes(c.try_into().unwrap())).collect())
    }
}

type Tensors = HashMap<String, (usize, usize, Vec<f32>)>;

fn tensor(t: &mut Tensors, name: &str) -> io::Result<(usize, usize, Vec<f32>)> {
    t.remove(name).ok_or_else(|| bad(&format!("missing tensor {}", name)))
}

fn lin(t: &mut Tensors, p: &str) -> io::Result<Lin> {
    let (out, inp, w) = tensor(t, &format!("{}.weight", p))?;
    let b = tensor(t, &format!("{}.bias", p))?.2;
    Ok(Lin { w, b, out, inp })
}

fn norm(t: &mut Tensors, p: &str) -> io::Result<Norm> {
    Ok(Norm { g: tensor(t, &format!("{}.weight", p))?.2, b: tensor(t, &format!("{}.bias", p))?.2 })
}

/// PyTorch packs query, key and value into one `in_proj`; split it.
fn attn(t: &mut Tensors, p: &str, d: usize) -> io::Result<Attn> {
    let (_, inp, w) = tensor(t, &format!("{}.in_proj_weight", p))?;
    let b = tensor(t, &format!("{}.in_proj_bias", p))?.2;
    let packed = Lin { w, b, out: 3 * d, inp };
    Ok(Attn { q: packed.rows(0, d), k: packed.rows(d, 2 * d), v: packed.rows(2 * d, 3 * d), o: lin(t, &format!("{}.out_proj", p))? })
}

impl NeuralG2P {
    pub fn load(path: &str) -> io::Result<Self> {
        let buf = fs::read(path)?;
        let mut r = Reader { buf: &buf, pos: 0 };
        if r.take(4)? != b"SEAN" {
            return Err(bad("not a model file"));
        }
        if r.u32()? != 1 {
            return Err(bad("unsupported version"));
        }
        let d = r.u32()? as usize;
        let layers = r.u32()? as usize;
        let heads = r.u32()? as usize;
        let _ffn = r.u32()? as usize;
        let max_pos = r.u32()? as usize;
        let ng = r.u32()? as usize;
        let np = r.u32()? as usize;
        let mut graphemes = HashMap::new();
        for i in 0..ng {
            let s = r.str()?;
            let c = s.chars().next().ok_or_else(|| bad("empty grapheme"))?;
            graphemes.insert(c, i + 3);
        }
        let mut phonemes = vec![String::new(); 3];
        for _ in 0..np {
            phonemes.push(r.str()?);
        }

        let mut t: Tensors = HashMap::new();
        for _ in 0..r.u32()? {
            let name = r.str()?;
            let rows = r.u32()? as usize;
            let cols = r.u32()? as usize;
            let data = match r.u8()? {
                0 => r.f32s(rows * cols)?,
                1 => {
                    let scales = r.f32s(rows)?;
                    let q = r.take(rows * cols)?;
                    let mut v = Vec::with_capacity(rows * cols);
                    for (row, s) in scales.iter().enumerate() {
                        v.extend(q[row * cols..(row + 1) * cols].iter().map(|&b: &u8| (b as i8) as f32 * s));
                    }
                    v
                }
                _ => return Err(bad("unknown dtype")),
            };
            t.insert(name, (rows, cols, data));
        }

        let mut enc = Vec::new();
        let mut dec = Vec::new();
        for i in 0..layers {
            let e = format!("t.encoder.layers.{}", i);
            enc.push(EncLayer {
                n1: norm(&mut t, &format!("{}.norm1", e))?,
                sa: attn(&mut t, &format!("{}.self_attn", e), d)?,
                n2: norm(&mut t, &format!("{}.norm2", e))?,
                ff: FeedForward { l1: lin(&mut t, &format!("{}.linear1", e))?, l2: lin(&mut t, &format!("{}.linear2", e))? },
            });
            let p = format!("t.decoder.layers.{}", i);
            dec.push(DecLayer {
                n1: norm(&mut t, &format!("{}.norm1", p))?,
                sa: attn(&mut t, &format!("{}.self_attn", p), d)?,
                n2: norm(&mut t, &format!("{}.norm2", p))?,
                ca: attn(&mut t, &format!("{}.multihead_attn", p), d)?,
                n3: norm(&mut t, &format!("{}.norm3", p))?,
                ff: FeedForward { l1: lin(&mut t, &format!("{}.linear1", p))?, l2: lin(&mut t, &format!("{}.linear2", p))? },
            });
        }
        let out = lin(&mut t, "o")?;
        let src_emb = tensor(&mut t, "se.weight")?.2;
        let tgt_emb = tensor(&mut t, "te.weight")?.2;
        let pos_emb = tensor(&mut t, "pos.weight")?.2;
        let enc_norm = norm(&mut t, "t.encoder.norm")?;
        let dec_norm = norm(&mut t, "t.decoder.norm")?;
        if src_emb.len() < (ng + 3) * d || tgt_emb.len() < (np + 3) * d || pos_emb.len() < max_pos * d {
            return Err(bad("embedding tables are smaller than the header says"));
        }
        if out.out != phonemes.len() {
            return Err(bad("output size does not match the phoneme table"));
        }
        Ok(Self { d, heads, max_pos, graphemes, phonemes, src_emb, tgt_emb, pos_emb, enc, enc_norm, dec, dec_norm, out })
    }

    fn emb(&self, table: &[f32], id: usize, pos: usize) -> Vec<f32> {
        let d = self.d;
        table[id * d..(id + 1) * d].iter().zip(&self.pos_emb[pos * d..(pos + 1) * d]).map(|(a, b)| a + b).collect()
    }

    /// Multi-head attention of one query over `keys`/`values` (one vector per
    /// position, already projected). Returns the output-projected result.
    fn attend(&self, a: &Attn, q: &[f32], keys: &[Vec<f32>], values: &[Vec<f32>]) -> Vec<f32> {
        let hd = self.d / self.heads;
        let scale = 1.0 / (hd as f32).sqrt();
        let mut ctx = vec![0f32; self.d];
        for h in 0..self.heads {
            let r = h * hd..(h + 1) * hd;
            let scores: Vec<f32> = keys.iter().map(|k: &Vec<f32>| dot(&q[r.clone()], &k[r.clone()]) * scale).collect();
            let m = scores.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let ex: Vec<f32> = scores.iter().map(|s: &f32| (s - m).exp()).collect();
            let z: f32 = ex.iter().sum();
            for (w, v) in ex.iter().zip(values) {
                let w = w / z;
                for (c, x) in ctx[r.clone()].iter_mut().zip(&v[r.clone()]) {
                    *c += w * x;
                }
            }
        }
        a.o.apply(&ctx)
    }

    /// True if the model can read `word`: every letter is in its alphabet and
    /// the word is no longer than the longest it was trained on.
    pub fn accepts(&self, word: &str) -> bool {
        let n = word.chars().count();
        n > 0 && n <= MAX_IN.min(self.max_pos) && word.chars().all(|c: char| self.graphemes.contains_key(&c))
    }

    /// Phonemes for a lowercase `word`, or `None` if the model cannot read it
    /// or does not finish within `MAX_OUT` steps.
    pub fn predict(&self, word: &str) -> Option<String> {
        if !self.accepts(word) {
            return None;
        }
        let ids: Vec<usize> = word.chars().map(|c: char| self.graphemes[&c]).collect();

        // Encoder.
        let mut xs: Vec<Vec<f32>> = ids.iter().enumerate().map(|(p, &i)| self.emb(&self.src_emb, i, p)).collect();
        for l in &self.enc {
            let hs: Vec<Vec<f32>> = xs.iter().map(|x: &Vec<f32>| l.n1.apply(x)).collect();
            let ks: Vec<Vec<f32>> = hs.iter().map(|h: &Vec<f32>| l.sa.k.apply(h)).collect();
            let vs: Vec<Vec<f32>> = hs.iter().map(|h: &Vec<f32>| l.sa.v.apply(h)).collect();
            for (x, h) in xs.iter_mut().zip(&hs) {
                let a = self.attend(&l.sa, &l.sa.q.apply(h), &ks, &vs);
                for (xi, ai) in x.iter_mut().zip(&a) { *xi += ai; }
            }
            for x in xs.iter_mut() {
                let f = l.ff.apply(&l.n2.apply(x));
                for (xi, fi) in x.iter_mut().zip(&f) { *xi += fi; }
            }
        }
        let mem: Vec<Vec<f32>> = xs.iter().map(|x: &Vec<f32>| self.enc_norm.apply(x)).collect();

        // Cross-attention keys and values are fixed for the whole decode.
        let cross: Vec<(Vec<Vec<f32>>, Vec<Vec<f32>>)> = self.dec.iter().map(|l: &DecLayer| {
            (mem.iter().map(|m: &Vec<f32>| l.ca.k.apply(m)).collect(), mem.iter().map(|m: &Vec<f32>| l.ca.v.apply(m)).collect())
        }).collect();

        // Greedy decoder with a key/value cache per layer.
        let mut cache: Vec<(Vec<Vec<f32>>, Vec<Vec<f32>>)> = vec![(Vec::new(), Vec::new()); self.dec.len()];
        let mut tok = BOS;
        let mut out = String::new();
        for step in 0..MAX_OUT.min(self.max_pos) {
            let mut x = self.emb(&self.tgt_emb, tok, step);
            for (li, l) in self.dec.iter().enumerate() {
                let h = l.n1.apply(&x);
                cache[li].0.push(l.sa.k.apply(&h));
                cache[li].1.push(l.sa.v.apply(&h));
                let a = self.attend(&l.sa, &l.sa.q.apply(&h), &cache[li].0, &cache[li].1);
                for (xi, ai) in x.iter_mut().zip(&a) { *xi += ai; }
                let h = l.n2.apply(&x);
                let a = self.attend(&l.ca, &l.ca.q.apply(&h), &cross[li].0, &cross[li].1);
                for (xi, ai) in x.iter_mut().zip(&a) { *xi += ai; }
                let f = l.ff.apply(&l.n3.apply(&x));
                for (xi, fi) in x.iter_mut().zip(&f) { *xi += fi; }
            }
            let logits = self.out.apply(&self.dec_norm.apply(&x));
            let next = logits.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i).unwrap_or(EOS);
            if next == EOS {
                return if out.is_empty() { None } else { Some(out) };
            }
            if next < 3 {
                return None;
            }
            out.push_str(&self.phonemes[next]);
            tok = next;
        }
        None
    }
}
