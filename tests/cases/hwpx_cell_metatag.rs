//! 고정형·관계형 회귀. 문서 #1296의 셀별 subList 메타데이터와 필드 이름을 대조한다.
//! 주석 갱신 2026-12-22T02:02:32+09:00 (새 파일).
//! 2026-12-22 원본 XML의 156742286은 12개, 156690746은 1개의 metatag를 갖는다.
//! 합성 표로 XML 저장 속성과 셀 소속만 검사한다. 화면 배치 검사는 해당하지 않는다.

use rhwp::parser::hwpx::{parse_hwpx, section::parse_hwpx_section};
use rhwp::serializer::hwpx::serialize_hwpx;
use rhwp::DocumentCore;
use std::io::Read;

#[test]
fn cell_metadata_survives_nested_and_repeated_saves() {
    let xml = r##"<hs:sec xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph"
        xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section">
      <hp:p id="0" paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0">
      <hp:tbl rowCnt="1" colCnt="3" borderFillIDRef="1"><hp:tr>
        <hp:tc name="바깥" borderFillIDRef="1">
          <hp:subList metatag="{&quot;name&quot;:&quot;#기관명&quot;}">
            <hp:p paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0"><hp:t>기관</hp:t>
              <hp:tbl rowCnt="1" colCnt="1" borderFillIDRef="1"><hp:tr>
                <hp:tc name="안쪽" borderFillIDRef="1">
                  <hp:subList metatag="A&amp;B &lt;사본&gt; &quot;인용&quot;">
                    <hp:p paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0"><hp:t>내용</hp:t></hp:run></hp:p>
                  </hp:subList>
                  <hp:cellAddr colAddr="0" rowAddr="0"/>
                </hp:tc>
              </hp:tr></hp:tbl>
            </hp:run></hp:p>
          </hp:subList>
          <hp:cellAddr colAddr="0" rowAddr="0"/>
        </hp:tc>
        <hp:tc name="빈값" borderFillIDRef="1">
          <hp:subList metatag=""/><hp:cellAddr colAddr="1" rowAddr="0"/>
        </hp:tc>
        <hp:tc name="없음" borderFillIDRef="1">
          <hp:subList/><hp:cellAddr colAddr="2" rowAddr="0"/>
        </hp:tc>
      </hp:tr></hp:tbl>
      <hp:t/></hp:run></hp:p></hs:sec>"##;
    let mut blank = DocumentCore::new_empty();
    blank.create_blank_document_native().unwrap();
    let mut doc = blank.document().clone();
    doc.sections = vec![parse_hwpx_section(xml).unwrap()];
    for _ in 0..2 {
        let bytes = serialize_hwpx(&doc).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut saved = String::new();
        archive
            .by_name("Contents/section0.xml")
            .unwrap()
            .read_to_string(&mut saved)
            .unwrap();
        let tree = roxmltree::Document::parse(&saved).unwrap();
        let cells: Vec<_> = tree
            .descendants()
            .filter(|el| el.has_tag_name("tc"))
            .map(|tc| {
                let sub = tc.children().find(|el| el.has_tag_name("subList")).unwrap();
                let addr = tc
                    .children()
                    .find(|el| el.has_tag_name("cellAddr"))
                    .unwrap();
                (
                    tc.attribute("name").unwrap(),
                    addr.attribute("colAddr").unwrap(),
                    sub.attribute("metatag"),
                )
            })
            .collect();
        assert_eq!(
            cells,
            [
                ("바깥", "0", Some(r##"{"name":"#기관명"}"##)),
                ("안쪽", "0", Some("A&B <사본> \"인용\"")),
                ("빈값", "1", Some("")),
                ("없음", "2", None),
            ]
        );
        doc = parse_hwpx(&bytes).unwrap();
    }
}
