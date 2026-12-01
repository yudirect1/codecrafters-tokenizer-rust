use fancy_regex::Regex;
use indexmap::IndexMap;
use std::collections::HashMap;
use std::fs;

pub fn decode(file: &String, merges: &String) -> Result<String, anyhow::Error> {
    let merges: Vec<[u32; 2]> = serde_json::from_str(&fs::read_to_string(merges)?)?;
    let ids: Vec<u32> = serde_json::from_str(&fs::read_to_string(file)?)?;

    let mut decoded_bytes: Vec<u8> = Vec::new();

    for unicode_byte in ids {
        let actual_bytes = decode_helper(unicode_byte, merges.clone());
        decoded_bytes.extend_from_slice(&actual_bytes);
    }

    Ok(String::from_utf8_lossy(&decoded_bytes).to_string())
}

fn decode_helper(unicode_byte: u32, merges: Vec<[u32; 2]>) -> Vec<u8> {
    let mut decoded_bytes = Vec::new();
    if unicode_byte <= 255 {
        let unicode_byte: u8 = u8::try_from(unicode_byte).expect("convert byte from u32 to u8");
        decoded_bytes.push(unicode_byte);
    } else if unicode_byte >= 256 {
        let index = usize::try_from(unicode_byte - 256).expect("convert index from u32 to u8");
        for component in merges[index] {
            decoded_bytes.extend_from_slice(&decode_helper(component, merges.clone()));
        }
    }

    decoded_bytes
}

pub fn encode_with_vocab_and_merges(
    file: &String,
    vocab_dir: &str,
    regex: Regex,
) -> Result<Vec<u32>, anyhow::Error> {
    let text: String = fs::read_to_string(file).expect("string to json");

    let vocab: HashMap<String, u32> =
        serde_json::from_str(&fs::read_to_string(format!("{vocab_dir}/vocab.json"))?)?;

    let merges_text = fs::read_to_string(format!("{vocab_dir}/merges.txt"))?;

    let split_merges: Vec<Vec<String>> = merges_text
        .lines()
        .skip(1) // skip the "#version:" header
        .map(|line| line.split(' ').map(str::to_string).collect())
        .collect();

    let merge_rules: Vec<(u32, u32, u32)> = split_merges
        .iter()
        .map(|m| {
            let merged = format!("{}{}", m[0], m[1]);
            (vocab[&m[0]], vocab[&m[1]], vocab[&merged])
        })
        .collect();

    let chunks: Vec<&str> = regex
        .find_iter(&text)
        .map(|m| m.map(|mat| mat.as_str()))
        .collect::<Result<Vec<_>, _>>()?;
    let byte_encoder = gpt2_byte_encoder();
    let chunks: Vec<Vec<u32>> = chunks
        .iter()
        .map(|chu| {
            chu.as_bytes()
                .iter()
                .map(|&byte| {
                    let symbol = byte_encoder[byte as usize].to_string();
                    vocab[&symbol]
                })
                .collect()
        })
        .collect();

    let mut ids = Vec::new();

    for mut chunk in chunks {
        let mut i = 0;
        let mut temporary_buf = Vec::new();

        for &(left, right, merged) in &merge_rules {
            if chunk.len() < 2 {
                break;
            }
            while i < chunk.len() {
                if i + 1 < chunk.len() && left == chunk[i] && right == chunk[i + 1] {
                    temporary_buf.push(merged);
                    i += 2;
                } else {
                    temporary_buf.push(chunk[i]);
                    i += 1;
                }
            }
            chunk = temporary_buf;
            temporary_buf = Vec::new();
            i = 0;
        }

        ids.extend_from_slice(&chunk);
    }

    Ok(ids)
}

fn gpt2_byte_encoder() -> [char; 256] {
    let mut bytes: Vec<u32> = (33u32..=126).chain(161..=172).chain(174..=255).collect();
    let mut chars: Vec<u32> = bytes.clone();
    let mut extra = 0u32;
    for b in 0u32..=255 {
        if !bytes.contains(&b) {
            bytes.push(b);
            chars.push(256 + extra);
            extra += 1;
        }
    }
    let mut table = ['\0'; 256];
    for (&b, &c) in bytes.iter().zip(chars.iter()) {
        table[b as usize] = char::from_u32(c).expect("valid char");
    }
    table
}

pub fn encode_with_regex(
    file: &String,
    merges: &String,
    regex: Regex,
) -> Result<Vec<u32>, anyhow::Error> {
    let merges = fs::read_to_string(merges).expect("read json file");
    let merges: Vec<[u32; 2]> = serde_json::from_str(&merges).expect("deserialize json");

    let text: String = fs::read_to_string(file).expect("string to json");

    let chunks: Vec<&str> = regex
        .find_iter(&text)
        .map(|m| m.map(|mat| mat.as_str()))
        .collect::<Result<Vec<_>, _>>()?;

    let chunks: Vec<Vec<u32>> = chunks
        .iter()
        .map(|chu| {
            chu.to_string()
                .into_bytes()
                .iter()
                .map(|&byte| u32::from(byte))
                .collect()
        })
        .collect();

    let mut ids = Vec::new();

    for mut chunk in chunks {
        let mut i = 0;
        let mut temporary_buf = Vec::new();
        let mut token_id: u32 = 256;

        for merge in merges.clone() {
            while i < chunk.len() {
                if ids.contains(&token_id) {
                    token_id += 1;
                }
                if i + 1 < chunk.len() && merge[0] == chunk[i] && merge[1] == chunk[i + 1] {
                    if let Some(index) = merges.iter().position(|item| item == &merge) {
                        temporary_buf.push(256 + index as u32);
                    } else {
                        temporary_buf.push(token_id);
                    }

                    i += 2;
                } else {
                    temporary_buf.push(chunk[i]);
                    i += 1;
                }
            }
            chunk = temporary_buf;
            temporary_buf = Vec::new();
            i = 0;
        }

        ids.extend_from_slice(&chunk);
    }

    Ok(ids)
}

pub fn encode(file: &String, merges: &String) -> Result<Vec<u32>, anyhow::Error> {
    let merges = fs::read_to_string(merges).expect("read json file");
    let merges: Vec<[u32; 2]> = serde_json::from_str(&merges).expect("deserialize json");

    let ids: Vec<u8> = fs::read(file).expect("string to json");
    let mut ids: Vec<u32> = ids.into_iter().map(u32::from).collect();

    let mut i = 0;
    let mut temporary_buf = Vec::new();
    let mut token_id = 256;

    for merge in merges {
        while i < ids.len() {
            if ids.contains(&token_id) {
                token_id += 1;
            }
            if i + 1 < ids.len() && merge[0] == ids[i] && merge[1] == ids[i + 1] {
                temporary_buf.push(token_id);
                i += 2;
            } else {
                temporary_buf.push(ids[i]);
                i += 1;
            }
        }
        ids = temporary_buf;
        temporary_buf = Vec::new();
        i = 0;
    }

    Ok(ids)
}

pub fn recursive_merge(
    file: &String,
    times: u32,
) -> Result<(Vec<u32>, Vec<[u32; 2]>), anyhow::Error> {
    let mut token_id: u32 = 256;
    let ids: Vec<u8> = fs::read(file).expect("string to json");
    let mut ids: Vec<u32> = ids.into_iter().map(u32::from).collect();

    let mut temporary_buf = Vec::new();
    let mut i = 0;

    // add pair to a vec
    let mut frequent_pairs: Vec<[u32; 2]> = Vec::new();

    for _ in 0..times {
        if let Some((num1, num2)) = find_top_pair(&ids) {
            frequent_pairs.push([num1, num2]);
            while i < ids.len() {
                if ids.contains(&token_id) {
                    token_id += 1;
                }
                if i + 1 < ids.len() && num1 == ids[i] && num2 == ids[i + 1] {
                    temporary_buf.push(token_id);
                    i += 2;
                } else {
                    temporary_buf.push(ids[i]);
                    i += 1;
                }
            }
            ids = temporary_buf;
            temporary_buf = Vec::new();
            i = 0;
        }
    }

    Ok((ids, frequent_pairs))
}

pub fn tokens_with_merge(data: &String, pair: &[u32]) -> Result<Vec<u32>, anyhow::Error> {
    let mut token_id: u32 = 256;
    let ids: Vec<u32> = serde_json::from_str(data).expect("read from json");

    while ids.contains(&token_id) {
        token_id += 1;
    }

    let mut merged = Vec::new();
    let mut i = 0;

    while i < ids.len() {
        if i + 1 < ids.len() && pair[0] == ids[i] && pair[1] == ids[i + 1] {
            merged.push(token_id);
            i += 2;
        } else {
            merged.push(ids[i]);
            i += 1;
        }
    }

    Ok(merged)
}

pub fn find_top_pair(data: &[u32]) -> Option<(u32, u32)> {
    let pairs = sort(data);
    pairs.iter().next().map(|((a, b), _)| (*a, *b))
}

fn sort(data: &[u32]) -> IndexMap<(u32, u32), usize> {
    let mut pairs: IndexMap<(u32, u32), usize> = IndexMap::new();

    for window in data.windows(2) {
        *pairs.entry((window[0], window[1])).or_insert(0) += 1;
    }

    // Highest appearance count first
    pairs.sort_by(|_, count1, _, count2| count2.cmp(count1));

    pairs
}
