use indexmap::IndexMap;

pub fn find_top_pair(data: &String) -> Option<(u32, u32)> {
    let mut pairs: IndexMap<(u32, u32), usize> = IndexMap::new();
    let ids: Vec<u32> = serde_json::from_str(data).expect("string to json");

    for window in ids.windows(2) {
        *pairs.entry((window[0], window[1])).or_insert(0) += 1;
    }

    // Highest appearance count first
    pairs.sort_by(|_, count1, _, count2| count2.cmp(count1));

    let ((num1, num2), _count) = pairs.iter().next().expect("find the most prevalent pair");

    Some((*num1, *num2))
}
