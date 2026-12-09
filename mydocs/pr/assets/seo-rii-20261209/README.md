# seo-rii PR 6건 공통 검증

`edwardkim`이 2026-12-09 KST에 리뷰 요청을 확인했다. 열린 Ready PR 8건 중 기존 리뷰어가 있는 #9598·#9599를 제외한 여섯 PR에 리뷰를 지정했다. [원 커밋과 리뷰어](reviewer-assignment.tsv).

| 원 PR | 제출 커밋 | 필수 CI | 대조한 경로 |
| --- | --- | --- | --- |
| [#10106](https://github.com/edwardkim/rhwp/pull/10106) | `b51f213d0c` | [성공](https://github.com/edwardkim/rhwp/actions/runs/48190769494/job/147943250894) | 정수 이동 SVG 배너와 소수 위상 |
| [#10107](https://github.com/edwardkim/rhwp/pull/10107) | `ac613da881` | [성공](https://github.com/edwardkim/rhwp/actions/runs/48161254321/job/147836957976) | 표와 중첩 표 히트 테스트 |
| [#10113](https://github.com/edwardkim/rhwp/pull/10113) | `9e69e95aec` | [성공](https://github.com/edwardkim/rhwp/actions/runs/48193284417/job/147942799971) | Native 크기 조회와 Studio 전체 쪽 정보 |
| [#10116](https://github.com/edwardkim/rhwp/pull/10116) | `9f59fdedc0` | [성공](https://github.com/edwardkim/rhwp/actions/runs/48198581476/job/147962214925) | 앞 쪽 단색 채움과 요청 순서에 따른 인쇄 |
| [#10117](https://github.com/edwardkim/rhwp/pull/10117) | `a0549be7e0` | [성공](https://github.com/edwardkim/rhwp/actions/runs/48204000706/job/147977946934) | 중첩 표 셀의 캐럿 |
| [#10118](https://github.com/edwardkim/rhwp/pull/10118) | `3368ecf12e` | [성공](https://github.com/edwardkim/rhwp/actions/runs/48204006436/job/147977843577) | 비표시 쪽 번호와 UTF-16 서식 경계 |

개별 및 위 순서의 누적 병합을 `0ac0b3c978095dc6fa810ed9755940f5b1bf8174`에서 시험했다. 누적 소스 `f5009de016caf580562569b07a649267b9f518bc`의 트리는 `919bc0c499ce187e081a6646bdcbb8eeef946fc3`이다. 두 작업의 `cursor_rect.rs` 변경을 함께 검증했고 제품 보정은 없었다. 기준 도구는 같은 전체 트리 `f532e226801219b5341864a3f250ca6f2b2dc0e9`였던 `cdd35ea2c8`의 실행 파일과 WASM 패키지이며 해시를 대조했다. [순서별 병합 트리](merge-tree.tsv).

Native는 최소 글꼴 환경의 집중 회귀 34건을 통과했다. SVG 배너의 24프레임에 같은 상대 RGBA를 얻었고 첫 프레임 뒤 캐시를 23회 사용했다. WASM은 최적화한 패키지를 Chrome 156에서 실행했다. 편람 포함 394쪽의 쪽 정보 전체, 표 히트 테스트 594곳, 편집과 재저장 뒤 중첩 셀 캐럿 네 지점, 1·9쪽 인쇄 요청 순서 대조가 기준과 같다. Studio 집중 검사 257개와 CI 단위 검사용 TypeScript가 통과했다. 원 커밋의 기존 Full CI와 필수 검사를 재사용했다. [실제 브라우저 대조](browser-comparison.json).

## 목표 문서 대조

96 DPI에서 `silhouette_raw_match_percent`로 비교했다. 표지와 rowbreak에는 한컴 2024, KTX와 용인시 서식에는 한컴 2020 Print를 사용했다. Native·fresh WASM에서 각각 38쪽 전부 후보의 PNG와 측정값이 기준과 같다.

| 입력 | 쪽 | Native 최저 | WASM 최저 |
| --- | ---: | ---: | ---: |
| SVG 표지 | 3 | [100.00%](native/svg-cover/silhouette.tsv) | [100.00%](wasm/svg-cover/silhouette.tsv) |
| rowbreak HWP | 18 | [98.75%](native/rowbreak/silhouette.tsv) | [98.54%](wasm/rowbreak/silhouette.tsv) |
| KTX-003 | 1 | [99.14%](native/ktx/silhouette.tsv) | [99.14%](wasm/ktx/silhouette.tsv) |
| 용인시 원본 | 8 | [97.79%](native/yongin/silhouette.tsv) | [97.59%](wasm/yongin/silhouette.tsv) |
| 용인시 두 번째 저장본 | 8 | [97.79%](native/yongin-resaved/silhouette.tsv) | [97.59%](wasm/yongin-resaved/silhouette.tsv) |

용인시 4쪽의 표 외곽과 양쪽 동의 구획, 문단과 날짜·서명란의 배치가 한컴 Print와 대응한다. 기존 출력에도 4쪽의 굵은 항목 제목 및 본문 글자 폭·획 차이가 있다. 기준 저장은 첫 비표시 슬롯 1개만 남겼다. 후보 저장은 `[37,45)`, `[45,53)`, `[53,61)`, `[75,83)` 네 슬롯과 서식 위치를 유지했다. 브라우저의 첫 셀에 한 글자를 삽입하니 슬롯 네 개가 한 칸씩 이동했다. 두 번째 무편집 저장본은 한컴 2020 재인쇄 입력과 `c4efae72d5da38fc7cd2c56864a93945ff05f8670c76be48b21dbbdcfff53ce2`로 같다. [Native 저장 대조](roundtrip-native.json) · [브라우저 저장 대조](roundtrip-browser.json).

[직접 판독, 대표 비교 PNG와 자동 분석 결과](visual-review.md).

## 보호 문서

보호 문서 24종의 Native·fresh WASM 각 2,632쪽을 실행했다. 입력·기준 PDF·조판 세대·DPI·backend·쪽 번호 조합이 정본 TSV 5,264행과 일대일로 대응한다. 정본 TSV의 SHA-256은 `db73d2a0ef0535ee68cb169d99314687166c2edd04c715edd75646d30c377eca`이다. 같은 공급 환경에서 기준과 후보의 점수·PNG가 5,264행 모두 동일했다. 새 하락·누락·PNG 차이는 0행이다. [행별 점수와 PNG 해시](protected-comparison.tsv) · [판정 요약](final-decision.json).

공식 하한보다 낮은 Native 420행과 WASM 201행에 이번 여섯 PR 한정으로 수용 결정을 적용했다. 농업직업교육 보고서 Native 202행과 WASM 182행은 양쪽에 `MunhwaGothicStd-Regular.otf`(`2a21cc8f1ec413efbdc5dfbc792724d14bc9345b8ab3e6e39de903ff68de9c62`)를 공급해 대조한 결과다. 나머지 Native 218행과 WASM 19행도 기준과 점수·PNG가 같다. 용인시 서식의 기존 글자 폭·굵기 차이도 같은 조건에서 수용했다. 이번 결정은 정본 하한과 공식 공급 목록을 갱신하는 근거로 사용하지 않았다.

## 원 PR 병합과 관련 이슈

원 PR을 위 순서로 각각 일반 merge했다. 각 병합 커밋의 두 부모, 검증한 트리, `devel` 반영을 확인했다. #4599·#8701은 더 넓은 작업을 추적하고 있으며 #4128·#6869는 기존 해결 상태다. [병합 커밋과 트리](ordinary-merges.tsv).
