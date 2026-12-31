// 매핑의 첫 글자와 끝 글자 사이에 빈 칸이 있다. 자모는 원본 배열과 공유한다.
const FIRST_PUA: u32 = PUA_OLDHANGUL_MAP[0].0;
const PUA_SPAN: usize = (PUA_OLDHANGUL_MAP[PUA_OLDHANGUL_MAP.len() - 1].0 - FIRST_PUA + 1) as usize;
static PUA_INDEX: [u16; PUA_SPAN] = {
    assert!(PUA_OLDHANGUL_MAP.len() < u16::MAX as usize);
    let mut index = [u16::MAX; PUA_SPAN];
    let mut i = 0;
    while i < PUA_OLDHANGUL_MAP.len() {
        index[(PUA_OLDHANGUL_MAP[i].0 - FIRST_PUA) as usize] = i as u16;
        i += 1;
    }
    index
};

/// 한양 PUA 문자를 자모 시퀀스로 변환한다. 범위 밖과 미배정 칸은 None이다.
pub fn map_pua_old_hangul(ch: char) -> Option<&'static [char]> {
    let offset = (ch as u32).checked_sub(FIRST_PUA)? as usize;
    let row = *PUA_INDEX.get(offset)?;
    PUA_OLDHANGUL_MAP.get(usize::from(row)).map(|pair| pair.1)
}

#[test]
fn indexed_pua_matches_sorted_table_for_every_scalar() {
    for ch in char::MIN..=char::MAX {
        let expected = PUA_OLDHANGUL_MAP
            .binary_search_by_key(&(ch as u32), |entry| entry.0)
            .ok()
            .map(|i| PUA_OLDHANGUL_MAP[i].1);
        assert_eq!(map_pua_old_hangul(ch), expected, "U+{:04X}", ch as u32);
    }
}
