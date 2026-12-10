use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

use crate::Result;

const MAGIC: &[u8; 4] = b"LXP2";
const MAX_EXPANSIONS: usize = 8;
const ALIAS_THRESHOLD: f32 = 0.9;
const SEMANTIC_MARGIN: f32 = 0.05;

fn acronym_matches(short: &str, full: &str) -> bool {
    if !(3..=10).contains(&short.len()) || !short.bytes().all(|c| c.is_ascii_uppercase()) {
        return false;
    }
    let words = full
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>();
    let initials = |skip: bool| {
        words
            .iter()
            .filter(|word| {
                !skip
                    || ![
                        "a", "an", "the", "of", "and", "for", "in", "on", "to", "with",
                    ]
                    .iter()
                    .any(|stop| word.eq_ignore_ascii_case(stop))
            })
            .map(|word| word.as_bytes()[0].to_ascii_uppercase())
            .collect::<Vec<_>>()
    };
    short.as_bytes() == initials(false) || short.as_bytes() == initials(true)
}

fn identifier_pair(a: &str, b: &str) -> bool {
    a.is_ascii()
        && b.is_ascii()
        && !a.chars().any(char::is_whitespace)
        && !b.chars().any(char::is_whitespace)
        && a.bytes().chain(b.bytes()).any(|c| c.is_ascii_uppercase())
}

pub struct Term {
    pub text: String,
    pub lang: String,
}

pub struct Model {
    pub terms: Vec<Term>,
    pub dim: usize,
    pub threshold: f32,
    vectors: Vec<i8>,
    norms: Vec<f32>,
    format: u8,
}

impl Model {
    pub fn quantize(terms: Vec<Term>, rows: &[Vec<f32>], threshold: f32) -> Result<Self> {
        let dim = rows.first().ok_or("empty model")?.len();
        if terms.len() != rows.len() || dim == 0 || dim > 4096 {
            return Err("invalid model dimensions".into());
        }
        let mut vectors = Vec::with_capacity(rows.len() * dim);
        for row in rows {
            let norm = row.iter().map(|x| x * x).sum::<f32>().sqrt();
            if row.len() != dim || !norm.is_finite() || norm == 0.0 {
                return Err("invalid training vector".into());
            }
            vectors.extend(row.iter().map(|x| (127.0 * x / norm).round() as i8));
        }
        Self::new(terms, dim, threshold, vectors, 2)
    }

    fn new(
        terms: Vec<Term>,
        dim: usize,
        threshold: f32,
        vectors: Vec<i8>,
        format: u8,
    ) -> Result<Self> {
        if terms.is_empty() || dim == 0 || dim > 4096 || vectors.len() != terms.len() * dim {
            return Err("invalid model dimensions".into());
        }
        if !threshold.is_finite() || !(-1.0..=1.0).contains(&threshold) {
            return Err("invalid model threshold".into());
        }
        let mut keys = std::collections::HashSet::new();
        for term in &terms {
            if term.text.is_empty()
                || term.text.trim().is_empty()
                || term.text.contains(['\n', '\r', '\t'])
                || term.lang.is_empty()
                || !term
                    .lang
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                || !keys.insert((term.lang.clone(), term.text.to_lowercase()))
            {
                return Err("empty, duplicate or line-breaking term".into());
            }
        }
        let norms = vectors
            .chunks_exact(dim)
            .map(|row| row.iter().map(|&v| i32::from(v).pow(2)).sum::<i32>() as f32)
            .map(f32::sqrt)
            .collect::<Vec<_>>();
        if norms.contains(&0.0) {
            return Err("zero model vector".into());
        }
        Ok(Self {
            terms,
            dim,
            threshold,
            vectors,
            norms,
            format,
        })
    }

    pub fn read(path: &Path) -> Result<Self> {
        let mut reader = BufReader::new(File::open(path)?);
        let mut magic = [0; 4];
        reader.read_exact(&mut magic)?;
        let format = match &magic {
            b"LXP2" => 2,
            b"LXP3" => 3,
            _ => return Err("invalid model magic".into()),
        };
        let mut word = [0; 4];
        reader.read_exact(&mut word)?;
        let count = u32::from_le_bytes(word) as usize;
        reader.read_exact(&mut word)?;
        let dim = u32::from_le_bytes(word) as usize;
        reader.read_exact(&mut word)?;
        let threshold = f32::from_le_bytes(word);
        if count == 0 || dim == 0 || dim > 4096 {
            return Err("invalid model dimensions".into());
        }
        let mut terms = Vec::new();
        let mut vectors = Vec::new();
        for _ in 0..count {
            let mut language_length = [0; 1];
            reader.read_exact(&mut language_length)?;
            let mut language = vec![0; language_length[0] as usize];
            reader.read_exact(&mut language)?;
            let mut length = [0; 2];
            reader.read_exact(&mut length)?;
            let mut text = vec![0; u16::from_le_bytes(length) as usize];
            reader.read_exact(&mut text)?;
            terms.push(Term {
                text: String::from_utf8(text)?,
                lang: String::from_utf8(language)?,
            });
            let mut row = vec![0; dim];
            reader.read_exact(&mut row)?;
            vectors.extend(row.into_iter().map(|x| x as i8));
        }
        if reader.read(&mut [0])? != 0 {
            return Err("trailing model data".into());
        }
        Self::new(terms, dim, threshold, vectors, format)
    }

    pub fn write(&self, path: &Path) -> Result<()> {
        let mut writer = BufWriter::new(File::create_new(path)?);
        writer.write_all(if self.format == 3 { b"LXP3" } else { MAGIC })?;
        writer.write_all(&u32::try_from(self.terms.len())?.to_le_bytes())?;
        writer.write_all(&u32::try_from(self.dim)?.to_le_bytes())?;
        writer.write_all(&self.threshold.to_le_bytes())?;
        for (term, row) in self.terms.iter().zip(self.vectors.chunks_exact(self.dim)) {
            writer.write_all(&[u8::try_from(term.lang.len())?])?;
            writer.write_all(term.lang.as_bytes())?;
            writer.write_all(&u16::try_from(term.text.len())?.to_le_bytes())?;
            writer.write_all(term.text.as_bytes())?;
            writer.write_all(&row.iter().map(|&x| x as u8).collect::<Vec<_>>())?;
        }
        writer.flush()?;
        Ok(())
    }

    pub fn neighbors(&self, query: &str, lang: &str) -> Vec<(&str, f32)> {
        let key = query.to_lowercase();
        let Some(index) = self
            .terms
            .iter()
            .position(|term| term.lang == lang && term.text.to_lowercase() == key)
        else {
            return Vec::new();
        };
        let input = &self.vectors[index * self.dim..(index + 1) * self.dim];
        let mut best = f32::NEG_INFINITY;
        let mut second = f32::NEG_INFINITY;
        let mut scores = self
            .vectors
            .chunks_exact(self.dim)
            .enumerate()
            .filter_map(|(i, row)| {
                if i == index || self.terms[i].lang != lang {
                    return None;
                }
                let dot = input
                    .iter()
                    .zip(row)
                    .map(|(&a, &b)| i32::from(a) * i32::from(b))
                    .sum::<i32>();
                let score = dot as f32 / (self.norms[index] * self.norms[i]);
                if score > best {
                    second = best;
                    best = score;
                } else if score > second {
                    second = score;
                }
                (score >= self.threshold.min(ALIAS_THRESHOLD))
                    .then_some((self.terms[i].text.as_str(), score))
            })
            .collect::<Vec<_>>();
        let query_term = self.terms[index].text.as_str();
        scores.retain(|&(candidate, score)| {
            if self.format == 2 {
                return score >= self.threshold;
            }
            let semantic = score >= self.threshold
                && score == best
                && best - second >= SEMANTIC_MARGIN
                && !identifier_pair(query_term, candidate);
            let alias = score >= ALIAS_THRESHOLD
                && (acronym_matches(query_term, candidate)
                    || acronym_matches(candidate, query_term));
            semantic || alias
        });
        scores.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        scores.truncate(MAX_EXPANSIONS);
        scores
    }
}
