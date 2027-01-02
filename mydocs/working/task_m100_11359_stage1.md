# 렌더링과 편집 위치 조회의 반복 할당 줄이기

[이슈 #11359](https://github.com/edwardkim/rhwp/issues/11359)에 네 항목을 등록하고 jangster77을 담당자로 지정했다. 기준은 upstream/devel의 add2010fe8b6fb612baaabf6554271fe54687def이다.

## 구현과 유지 조건

- SVG·Canvas2D에서는 인라인 개체 자리표시자를 제거한 원문으로 폭을 구한다. 이 두 경로에서만 한양 PUA의 남은 옛한글을 자모로 한 번 더 푼다. Native Skia에서는 개체 자리를 보존한다. 방점·조건부 하이픈·PUA는 기존 변환기로 보내며, 일반 문자열은 빌려 쓴다.
- 글자 묶음은 원문의 연속 바이트 범위를 가리킨다. 자모, 문맥 문자와 결합자, 티베트·미얀마 적층 문자의 시작 위치는 종전처럼 유니코드 문자 단위다. 공개 split_into_clusters 함수의 반환 자료형은 유지한다.
- Skia 글꼴 후보 캐시는 글꼴명과 요청 종류, 글꼴 스타일로 조회한다. 저장할 때만 글꼴명을 복사한다. 긴 이름과 과도한 후보 수에 대한 제한, 교체와 초기화 조건은 유지한다.
- 한 번의 클릭 판정에서 위치가 필요한 묶음만 좌표를 구한다. 저장된 유효한 좌표는 빌리고, 재계산이 필요한 경우 같은 클릭 안에서만 결과를 재사용한다. 한 문자로 취급하는 겹침은 클립 전 폭을 두 좌표로 보관한다. 줄·셀·글상자 선택 순서와 회전 글자·수식의 선행 판정은 바꾸지 않았다.

## 개별 검사

Ubuntu x86_64와 Rust 1.93.1에서 확인했다. cargo fmt, 테스트 목록·단위 테스트 분류 검사, rhwp 라이브러리의 Native Skia와 wasm32-unknown-unknown Clippy(-D warnings)를 통과했다.

release-test와 native-skia를 사용한 아래 8개 묶음의 테스트 44개가 통과했다. #536의 검사에 편집 전후 같은 본문 글자를 반복 클릭할 때 삽입한 글자 수만큼 위치가 바뀌는 경우를 추가했다.

| 묶음 | 통과 |
|---|---:|
| issue_536_native_interaction | 8 |
| native_skia_public_paint_contract | 13 |
| issue_7153_pua_symbol_identity | 4 |
| issue_7503_kerning_glyph_caret_cost | 6 |
| issue_5599_hancom_pua_display | 2 |
| issue_10272_native_geometry | 2 |
| issue_8701_native_caption_text | 5 |
| issue_8153_empty_overlap_carrier | 4 |

별도 Rust 실험에서 표본의 비어 있지 않은 문자열 12,699개와 다국어 경계 사례 12개의 글자 묶음 45,811개를 비교했다. 시작 인덱스와 문자열이 모두 일치했다. 표본 12,699개의 문맥 묶음 생성에 필요한 할당 호출은 74,986회에서 12,699회로 줄었다. 이 값은 문서 전체의 할당 횟수가 아니다.
