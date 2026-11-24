use indexmap::IndexMap;

pub fn tokens_with_merge(data: &String, pair: &[u32]) -> Result<Vec<u32>, anyhow::Error> {
    let mut token_id: u32 = 256;
    let ids: Vec<u32> = serde_json::from_str(data).expect("string to json");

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

pub fn find_top_pair(data: &String) -> Option<(u32, u32)> {
    let pairs = sort(data);

    let ((num1, num2), _count) = pairs.iter().next().expect("find the most prevalent pair");

    Some((*num1, *num2))
}

fn sort(data: &String) -> IndexMap<(u32, u32), usize> {
    let mut pairs: IndexMap<(u32, u32), usize> = IndexMap::new();
    let ids: Vec<u32> = serde_json::from_str(data).expect("string to json");

    for window in ids.windows(2) {
        *pairs.entry((window[0], window[1])).or_insert(0) += 1;
    }

    // Highest appearance count first
    pairs.sort_by(|_, count1, _, count2| count2.cmp(count1));

    pairs
}
