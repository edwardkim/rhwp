//! 메타파일을 SVG로 변환해도 원본 자르기 좌표계를 보존한다.

/// WMF 자르기 좌표가 기준으로 삼는 전체 범위.
///
/// 한컴 저장본에 imgDim(표 116 기준 이미지 크기)이 있으면 그 명시 범위를 먼저 소비한다.
/// imgDim이 없고 자르기가 메타파일의 원래 크기 전체(`wmf_natural_extent_hu`)와 같으면
/// 그림 전체를 고른 것이므로 그 크기가 기준이다 — 원본 개체 크기와 자르기가 같은 전체 창을
/// 기준으로 인정하는 `Picture::crop_reference_size` 와 같은 계약이다(#9379, 한/글 2020 Print 는
/// 이 그림을 자르지 않고 틀 전체에 그린다). 부분 선택도 15000 창을 벗어나면서
/// 원본 HU 범위 안에 온전히 들어가면 원래 크기를 쓴다. 자기 창을 장치에 맞춰 두고 자르기 레코드가
/// 없는 WMF([`wmf_maps_its_own_window`])도 원래 크기가 기준이다. 그 밖의 WMF는 두 축 모두 15000이다
/// (#6469). 자르기 영역을 좁히기만 하는 명령이 든 WMF는 한컴이 원래 크기를 읽지 못해 항상 15000을
/// 쓴다. 한컴 저장본도 이런 그림의 imgDim에 15000×15000을 적는다(문서 #668). 비트맵의 HU/픽셀 폴백이나 shape orgSz로 대신하지 않는다.
pub(crate) fn wmf_crop_reference(
    declared: Option<(u32, u32)>,
    wmf: Option<&[u8]>,
    crop: Option<(i32, i32, i32, i32)>,
) -> Option<(u32, u32)> {
    declared.filter(|&(w, h)| w > 0 && h > 0).or_else(|| {
        if wmf.is_some_and(wmf_sets_clip_region) {
            return Some((15000, 15000));
        }
        // 창 크기에서 창 원점을 뺀 값을 전체 크기로 적은 그림도 자르지 않은 그림이다.
        let reduced = wmf.and_then(wmf_origin_reduced_extent_hu);
        if let (Some((w, h)), Some((0, 0, right, bottom))) = (reduced, crop) {
            if i64::from(right) == i64::from(w) && i64::from(bottom) == i64::from(h) {
                return reduced;
            }
        }
        let natural = wmf.and_then(wmf_natural_extent_hu);
        let own_window = wmf.is_some_and(wmf_maps_its_own_window);
        Some(
            natural
                .filter(|&(w, h)| {
                    crop.is_some_and(|(left, top, right, bottom)| {
                        let full = left == 0
                            && top == 0
                            && i64::from(right) == i64::from(w)
                            && i64::from(bottom) == i64::from(h);
                        let partial = (own_window || right > 15000 || bottom > 15000)
                            && left >= 0
                            && top >= 0
                            && left < right
                            && top < bottom
                            && i64::from(right) <= i64::from(w)
                            && i64::from(bottom) <= i64::from(h);
                        full || partial
                    })
                })
                .unwrap_or((15000, 15000)),
        )
    })
}

/// 15000 정규 좌표계의 자르기 창을 그림 안으로 맞춘다.
///
/// 정규 좌표계는 그림 전체가 0..15000 이므로 오른쪽·아래 끝이 그 밖이면 그 변은 자르지 않은
/// 것이다. 문서 #668 의 두 그림은 원래 크기 단위(56340 등)로 끝을 적었고, 한/글 2020·2024 는
/// 끝 값을 줄이거나 늘려도 같은 그림을 인쇄한다. 원래 크기를 기준으로 쓰는 그림은 바꾸지 않는다.
pub(crate) fn crop_within_normalized_frame(
    crop: (i32, i32, i32, i32),
    reference: Option<(u32, u32)>,
) -> (i32, i32, i32, i32) {
    const EXTENT: i32 = 15000;
    let (left, top, right, bottom) = crop;
    let normalized = reference == Some((EXTENT as u32, EXTENT as u32));
    if !normalized || left >= EXTENT || top >= EXTENT {
        return crop;
    }
    (left, top, right.min(EXTENT), bottom.min(EXTENT))
}

/// 한컴이 WMF 그림의 원래 크기를 자르기 좌표(HWPUNIT)로 적는 값.
///
/// 원래 크기를 1/120 인치 단위로 반올림한 뒤 단위당 60 HWPUNIT으로 적는다.
/// - Placeable WMF: 경계 상자 / 인치당 논리 단위.
/// - 그 밖: 첫 META_SETWINDOWEXT 창 크기의 절댓값을 96 DPI 픽셀로 읽는다.
///
/// 실측(#9379): KAF 회의자료 창 282×228 → (21180, 17100), 240×89 → (18000, 6660),
/// 386×176 → (28980, 13200), 3972×657 → (297900, 49260); Placeable 1580×1590 @1000
/// → (11400, 11460). 크기를 정할 수 없으면 None.
pub(crate) fn wmf_natural_extent_hu(data: &[u8]) -> Option<(u32, u32)> {
    let i16_at = |offset: usize| -> Option<i16> {
        Some(i16::from_le_bytes(
            data.get(offset..offset + 2)?.try_into().ok()?,
        ))
    };
    if data.get(..4)? == PLACEABLE_KEY {
        let (left, top, right, bottom) = (i16_at(6)?, i16_at(8)?, i16_at(10)?, i16_at(12)?);
        let inch = u16::from_le_bytes(data.get(14..16)?.try_into().ok()?);
        if inch == 0 {
            return None;
        }
        let span = |a: i16, b: i16| (f64::from(b) - f64::from(a)).abs() / f64::from(inch) * 120.0;
        return Some((
            sixscore_to_hu(span(left, right))?,
            sixscore_to_hu(span(top, bottom))?,
        ));
    }
    let (_, (width, height)) = wmf_window(data)?;
    let px = |v: i16| f64::from(v).abs() * 1.25;
    Some((sixscore_to_hu(px(width))?, sixscore_to_hu(px(height))?))
}

/// 한컴이 창 크기를 오른쪽·아래 끝으로 읽어 창 원점을 뺀 값을 원래 크기로 적는 경우의 크기.
///
/// 실측(문서 #875 31쪽): 창 원점 (334, 91), 창 크기 4615×4042인 WMF의 자르기가 두 축 모두
/// (4615−334, 4042−91)인 (321060, 296340)이다. 한/글 2020 Print는 이 그림을 자르지 않고
/// 창 전체를 틀에 그린다. 원점이 두 축 모두 양수가 아니면 None.
fn wmf_origin_reduced_extent_hu(data: &[u8]) -> Option<(u32, u32)> {
    if data.get(..4)? == PLACEABLE_KEY {
        return None;
    }
    let ((left, top), (width, height)) = wmf_window(data)?;
    if left <= 0 || top <= 0 || width <= left || height <= top {
        return None;
    }
    let reduced = |extent: i16, origin: i16| (f64::from(extent) - f64::from(origin)) * 1.25;
    Some((
        sixscore_to_hu(reduced(width, left))?,
        sixscore_to_hu(reduced(height, top))?,
    ))
}

/// 메타파일 자르기 좌표가 기준으로 삼는 전체 범위. 메타파일이 아니면 문서가 적은 범위 그대로다.
pub(crate) fn crop_reference(
    mime: &str,
    declared: Option<(u32, u32)>,
    data: Option<&[u8]>,
    crop: Option<(i32, i32, i32, i32)>,
) -> Option<(u32, u32)> {
    match mime {
        "image/x-wmf" => wmf_crop_reference(declared, data, crop),
        "image/x-emf" => emf_crop_reference(declared, data, crop),
        _ => declared,
    }
}

/// EMF 자르기 좌표가 기준으로 삼는 전체 범위.
///
/// 저장본에 imgDim이 있으면 그 값을 쓴다. 없으면 자르기 창이 `emf_natural_extent_hu` 안에 있을 때
/// 그 크기가 기준이다. EMF를 변환한 SVG는 머리말의 frame으로 크기를 정하므로 그 크기에서 자르기
/// 단위를 추정하면 온전한 그림도 오른쪽과 아래가 잘린다(문서 #849 182·187쪽). 자르기 창이 그림
/// 밖으로 나가면 크기를 알 수 없으므로 기존 추론에 맡긴다.
pub(crate) fn emf_crop_reference(
    declared: Option<(u32, u32)>,
    emf: Option<&[u8]>,
    crop: Option<(i32, i32, i32, i32)>,
) -> Option<(u32, u32)> {
    declared.filter(|&(w, h)| w > 0 && h > 0).or_else(|| {
        let (left, top, right, bottom) = crop?;
        if let Some(full) = emf.and_then(|data| emf_full_crop_extent(data, crop)) {
            return Some(full);
        }
        emf.and_then(emf_natural_extent_hu).filter(|&(w, h)| {
            left >= 0
                && top >= 0
                && left < right
                && top < bottom
                && i64::from(right) <= i64::from(w)
                && i64::from(bottom) <= i64::from(h)
        })
    })
}

/// 자르기가 그림 전체면 그 끝점은 머리말 bounds의 픽셀당 1440이다.
///
/// 실측(문서 #641 76·77·87쪽, 한/글 2020 Print): bounds 4034×4402, 자르기 (5808960, 6338880).
fn emf_full_crop_extent(data: &[u8], crop: Option<(i32, i32, i32, i32)>) -> Option<(u32, u32)> {
    let (left, top, right, bottom) = crop?;
    let edge = |offset: usize| -> Option<i64> {
        Some(i64::from(i32::from_le_bytes(
            data.get(offset..offset + 4)?.try_into().ok()?,
        )))
    };
    let full = (
        (edge(16)? - edge(8)?) * 1440,
        (edge(20)? - edge(12)?) * 1440,
    );
    ((left, top) == (0, 0) && full == (i64::from(right), i64::from(bottom)))
        .then_some((u32::try_from(right).ok()?, u32::try_from(bottom).ok()?))
}

/// 한컴이 EMF 그림의 원래 크기를 자르기 좌표(HWPUNIT)로 적는 값.
///
/// 머리말 bounds의 폭과 높이를 96 DPI 픽셀로 읽고 WMF와 같이 1/120 인치로 반올림한다.
/// 저장된 imgDim과 같다: 432×143 → (32400, 10740), 733×994 → (54960, 74580),
/// 445×113 → (33360, 8460). frame에서 환산한 크기와는 다르다.
pub(crate) fn emf_natural_extent_hu(data: &[u8]) -> Option<(u32, u32)> {
    let i32_at = |offset: usize| -> Option<f64> {
        Some(f64::from(i32::from_le_bytes(
            data.get(offset..offset + 4)?.try_into().ok()?,
        )))
    };
    let (left, top, right, bottom) = (i32_at(8)?, i32_at(12)?, i32_at(16)?, i32_at(20)?);
    Some((
        sixscore_to_hu((right - left) * 1.25)?,
        sixscore_to_hu((bottom - top) * 1.25)?,
    ))
}

const PLACEABLE_KEY: [u8; 4] = [0xD7, 0xCD, 0xC6, 0x9A];

/// 1/120 인치 반올림(0.5는 0에서 먼) → 60 HU.
fn sixscore_to_hu(sixscore: f64) -> Option<u32> {
    let units = sixscore.round();
    (units.is_finite() && units > 0.0 && units <= f64::from(u32::MAX / 60))
        .then(|| units as u32 * 60)
}

/// 표준 WMF의 첫 창 크기와 그 앞에 적힌 창 원점: ((왼쪽, 위), (너비, 높이)).
fn wmf_window(data: &[u8]) -> Option<((i16, i16), (i16, i16))> {
    const META_SETWINDOWORG: u16 = 0x020B;
    const META_SETWINDOWEXT: u16 = 0x020C;
    // 인자 순서는 y, x다.
    let pair_at = |offset: usize| -> Option<(i16, i16)> {
        let raw = data.get(offset..offset + 4)?;
        Some((
            i16::from_le_bytes([raw[2], raw[3]]),
            i16::from_le_bytes([raw[0], raw[1]]),
        ))
    };
    // 표준 메타파일 머리(18바이트) 뒤 레코드: [크기(워드) u32][함수 u16][인자…].
    let mut offset = 18usize;
    let mut origin = (0, 0);
    while let Some(head) = data.get(offset..offset + 6) {
        let words = u32::from_le_bytes(head[0..4].try_into().ok()?) as usize;
        let function = u16::from_le_bytes(head[4..6].try_into().ok()?);
        match function {
            META_SETWINDOWORG => origin = pair_at(offset + 6)?,
            META_SETWINDOWEXT => return Some((origin, pair_at(offset + 6)?)),
            _ => {}
        }
        if words < 3 || function == 0 {
            return None;
        }
        offset = offset.checked_add(words.checked_mul(2)?)?;
    }
    None
}

/// 표준 WMF에 자르기 영역을 좁히는 META_INTERSECTCLIPRECT가 있는가.
///
/// 문서 #668 133쪽 그림의 자르기 값을 아홉 가지로 바꿔 한/글 2020에서 인쇄하면 창 크기와 무관하게
/// 15000 기준으로 잘리고, 같은 그림에서 이 명령만 지우면 원래 크기 기준으로 바뀐다. 문서 버전·
/// 그림 레코드 길이·WMFC 주석·SaveDC는 결과를 바꾸지 않는다.
///
/// META_SELECTCLIPREGION이 함께 있으면 해당하지 않는다. 이 명령은 한컴이 그림 틀에 건 자르기까지
/// 풀어, 같은 그림에 넣어 인쇄하면 잘려야 할 부분이 틀 밖에 그대로 그려진다. 틀 안에 자른 그림으로
/// 나타낼 수 없으므로 기존 기준을 유지한다.
fn wmf_sets_clip_region(data: &[u8]) -> bool {
    const META_INTERSECTCLIPRECT: u16 = 0x0416;
    const META_SELECTCLIPREGION: u16 = 0x012C;
    if data.get(..4) == Some(&PLACEABLE_KEY[..]) {
        return false;
    }
    let mut offset = 18usize;
    let mut narrowed = false;
    while let Some(&[a, b, c, d, low, high]) = data.get(offset..offset + 6) {
        let function = u16::from_le_bytes([low, high]);
        if function == META_SELECTCLIPREGION {
            return false;
        }
        narrowed |= function == META_INTERSECTCLIPRECT;
        let words = u32::from_le_bytes([a, b, c, d]) as usize;
        if words < 3 || function == 0 {
            break;
        }
        let Some(next) = words
            .checked_mul(2)
            .and_then(|bytes| offset.checked_add(bytes))
        else {
            break;
        };
        offset = next;
    }
    narrowed
}

/// 표준 WMF가 `META_SETMAPMODE(MM_ANISOTROPIC)`으로 자기 창을 정하고, 장치 창(viewport)이나
/// `META_INTERSECTCLIPRECT`는 쓰지 않는다. 한/글은 이런 그림의 자르기를 창 크기로 읽는다.
///
/// 실측(문서 #593 101쪽, 한/글 2020 Print): 창 6272×3293에 자르기가 (0, 0, 15000, 15000)인 그림은
/// 왼쪽 위 200×200만 보여 빈 칸으로 인쇄된다. 같은 WMF에서 `SETMAPMODE`를 빼거나
/// `INTERSECTCLIPRECT`를 한 번 넣으면 전체가 인쇄되고, 문서 #879의 WMF에서 `INTERSECTCLIPRECT`를
/// 빼면 거꾸로 창 크기 기준으로 잘린다.
fn wmf_maps_its_own_window(data: &[u8]) -> bool {
    const META_SETMAPMODE: u16 = 0x0103;
    const META_SETVIEWPORTORG: u16 = 0x020D;
    const META_SETVIEWPORTEXT: u16 = 0x020E;
    const META_INTERSECTCLIPRECT: u16 = 0x0416;
    const MM_ANISOTROPIC: u16 = 8;
    if data.starts_with(&PLACEABLE_KEY) {
        return false;
    }
    let mut offset = 18usize;
    let mut anisotropic = false;
    while let Some(head) = data.get(offset..offset + 6) {
        let words = u32::from_le_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let function = u16::from_le_bytes([head[4], head[5]]);
        match function {
            META_SETMAPMODE => {
                anisotropic = data
                    .get(offset + 6..offset + 8)
                    .is_some_and(|mode| u16::from_le_bytes([mode[0], mode[1]]) == MM_ANISOTROPIC);
            }
            META_SETVIEWPORTORG | META_SETVIEWPORTEXT | META_INTERSECTCLIPRECT => return false,
            _ => {}
        }
        if words < 3 || function == 0 {
            break;
        }
        let Some(next) = words
            .checked_mul(2)
            .and_then(|bytes| offset.checked_add(bytes))
        else {
            break;
        };
        offset = next;
    }
    anisotropic
}

/// 변환기가 만든 SVG의 논리 viewport 크기. 정수 픽셀로 반올림하지 않는다.
/// WMF 변환기의 width/height도 이 viewport와 같으므로 Canvas source rect와
/// 중첩 SVG의 source rect가 같은 좌표계를 소비한다.
pub(crate) fn svg_viewport(data: &[u8]) -> Option<(f64, f64)> {
    let xml = roxmltree::Document::parse(std::str::from_utf8(data).ok()?).ok()?;
    let root = xml.root_element();
    if root.tag_name().name() != "svg" {
        return None;
    }
    let values = root
        .attribute("viewBox")?
        .split(|c: char| c.is_ascii_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .map(str::parse::<f64>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    if values.len() != 4 || values.iter().any(|n| !n.is_finite()) {
        return None;
    }
    let (w, h) = (values[2], values[3]);
    (w > 0.0 && h > 0.0).then_some((w, h))
}
