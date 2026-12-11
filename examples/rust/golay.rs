// Cyclic binary Golay(23,12,7) hard-decision teaching decoder.
const G: u32 = 0xAE3;

fn remainder(mut x: u32) -> usize {
    while x >= 1 << 11 {
        x ^= G << (20 - x.leading_zeros());
    }
    x as usize
}

fn encode(m: u32) -> Option<u32> {
    if m >= 4096 { return None; }
    let x = m << 11;
    Some(x ^ remainder(x) as u32)
}

fn leaders() -> [u32; 2048] {
    let mut table = [u32::MAX; 2048];
    let mut put = |e| {
        let ent = &mut table[remainder(e)];
        assert_eq!(*ent, u32::MAX);
        *ent = e;
    };
    put(0);
    for i in 0..23 {
        put(1 << i);
        for j in i+1..23 {
            put((1 << i) | (1 << j));
            for k in j+1..23 { put((1 << i) | (1 << j) | (1 << k)); }
        }
    }
    assert!(!table.contains(&u32::MAX));
    table
}

fn decode(y: u32, table: &[u32;2048]) -> Option<u32> {
    if y >= 1 << 23 { return None; }
    Some((y ^ table[remainder(y)]) >> 11)
}

fn main() {
    let tx = encode(0).unwrap();
    let e = 0x63;
    println!("four flips from zero: {e:#05x}; decoded message: {}", decode(tx ^ e, &leaders()).unwrap());
}

#[test]
fn exhaustive_and_oracle() {
    let mut words: Vec<u32> = (0..4096).map(|q| (0..12).filter(|i| q >> i & 1 == 1)
        .fold(0, |v,i| v ^ (G << i))).collect();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(),4096);
    assert_eq!(words[1..].iter().map(|w|w.count_ones()).min(),Some(7));
    let mut systematic: Vec<_> = (0..4096).map(|m|encode(m).unwrap()).collect();
    systematic.sort_unstable();
    assert_eq!(systematic,words);
    let table = leaders();
    for m in [0,1,0x123,0x555,0xAAA,4095] {
        for e in table {
            assert_eq!(decode(encode(m).unwrap() ^ e,&table),Some(m));
        }
    }
    for y in [0,0x63,0xAE3,0x51125,0x3FFFFF,0x7FFFFF] {
        let best = words.iter().min_by_key(|&&v| (v^y).count_ones()).unwrap();
        assert_eq!(decode(y,&table),Some(best >> 11));
    }
    assert_eq!(decode(0x63,&table),Some(1));
    assert_eq!(decode(1<<23,&table),None);
}
