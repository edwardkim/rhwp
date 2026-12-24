# PR #10736 리뷰 — HWPX·HWP 저장 속성 보존

## 최종 판정

**메인터너 보정 후 승인 — 원 PR의 저장 속성 보존 주장을 독립 실물과 실제 저장 경로에서 확인했다.** 신규 입력 코퍼스 검사와 통합 PR #10744의 code head CI(34 성공·7 skip)까지 통과했다. 문서-only trailing head와 병합 조건을 확인한다.

## 접수 및 변경 검토

- [원 PR #10736](https://github.com/edwardkim/rhwp/pull/10736), planet6897, 최종 head `aee1a18a754dfc99d7a6b0f8f83cfa89c0719d2a`. 리뷰어 `jangster77`를 지정했다. 원 head CI 성공 31개(상태 문맥 포함), skip 8개, neutral 1개, 실패 0개.
- 최신 devel `d8a585049085767c8d79f60940f26f9c210978ee`, 체리픽 `43db8a07129d642124f816370a68c15348a54586`, 메인터너 보정 `f9175fbf91c1a5ceba49ad6b474e31876cdf19a9`, 추가 입력 커밋 `b3b27b32d54cb28663e1bb54686c1d8584ab2858`. 병합 시뮬레이션 충돌 0건.
- 수식 `numberingType`, OLE `objectType`·`eqBaseLine`·`hasMoniker`·`drawAspect`, 캡션 `lineWrap`의 HWPX 원문 속성 및 HWP5 bit field를 확인했다. 양쪽 저장기와 `--verify`에 보존 계약이 연결되며 공통 개체 편집의 번호 범주 마스크도 두 비트 전체를 유지한다.

## 메인터너 보정

실물 OLE의 `hasMoniker="0"`만 유효 XML boolean `true`로 바꿔 편집·저장하면 수정 전에는 `0`이 재방출됐다. 공통 boolean 파서로 처리해 HWPX의 `1`과 HWP5 bit 8을 모두 보존한다. HML 수식 요소가 암시하는 `EQUATION`과 명시적 `NONE`은 서로 다른 범주다. 원 PR의 HML 저장 preflight가 `NONE`을 허용해 재열면 `EQUATION`으로 바뀌는 반례를 확인했고, 표현 불가능한 범주를 명시적으로 차단했다. 기존 암시적 수식 번호 범주는 허용한다.

수정 전 두 테스트가 실패하고 보정 후 docs1273 6건, HML serializer 30건이 모두 통과했다. [보정 원인과 반례](../../tech/investigations/pr10736/maintainer-review.md).

## 독립 저장 대조 및 검증 입력 커밋 확인

원 PR에 포함되지 않은 세 원본을 국가법령정보센터에서 확보했으며 제출 SHA-256과 각각 일치했다. 한컴 2024(13.0.0.4225) MCP로 HWP 재저장한 독립 대조본도 검토 branch에 보존했다. 원 PR 공개 실물 4종, 독립 실물 3종, 합성 1종의 HWPX와 한컴 HWP 레코드에서 대상 속성이 모두 일치한다. 캡션의 표·개체 소유 관계를 레코드 level로 확인해 중간 `CTRL_DATA`가 있더라도 누락 없이 검증했다.

| 원본 ID | 추가 확인한 특징 | 결과 |
| --- | --- | --- |
| 2595979 | OLE EQUATION 기준선 | 원본·한컴·Native·WASM 일치 |
| 3068005 | 수식 134개, OLE 9개, 캡션 30개(8 SQUEEZE) | 원본·한컴·Native·WASM 일치 |
| 3248143 | 수식 19개, 캡션 5개(1 SQUEEZE) | 원본·한컴·Native·WASM 일치 |

- [공식 원본 출처·MCP 영수증](../assets/issues-oldest-batch29-20261224/official-source-receipts.json) · [원문-한컴 레코드 대조](../assets/issues-oldest-batch29-20261224/source-hancom-attributes.json).
- **검증 입력 커밋 확인: 충족.** 실물·합성·한컴 저장본 16종과 HML/HWP3 대조 입력 2종의 실제 파일 내용과 해당 commit의 Git blob SHA-256을 일치 확인했다. [18종 파일 경로·SHA·커밋](../assets/issues-oldest-batch29-20261224/input-commit-manifest.json).
- Native 실제 편집 및 두 번 저장·재열기 **64/64건**, fresh WASM 동일 검사 **64/64건**, 기준 WASM에서 만든 이전 저장본을 후보로 재열고 저장 **20/20건** 일치. [Native](../assets/issues-oldest-batch29-20261224/native-attribute-comparison.json) · [WASM](../assets/issues-oldest-batch29-20261224/wasm-attribute-comparison.json) · [이전 저장본](../assets/issues-oldest-batch29-20261224/legacy-reopen-comparison.json).

## 렌더 영향과 공통 조판 원칙

**조판·렌더링 변경 비해당.** renderer 소비처를 조사했고 본 수정의 속성은 저장 표현에 사용된다. 최신 devel 실행 파일과 후보 실행 파일의 Native SVG, 최신 devel에 해당하는 #10743 표준 CI WASM과 후보 fresh WASM의 SVG를 같은 입력별로 비교했다. **18문서 367쪽씩, 총 734쪽 SVG 바이트 해시와 쪽수가 모두 동일**하다. 기존 보호문서 전쪽 반복 검사와 공식 Print PDF 수치 비교는 저장 계약의 검증 범위에 해당하지 않는다. [전쪽 해시](../assets/issues-oldest-batch29-20261224/render-hash-comparison.json) · [기준 WASM 영수증](../assets/issues-oldest-batch29-20261224/base-ci-wasm-identity.json). 원 PR에서도 기준·후보 39문서 708쪽 SVG 완전 일치를 기록했다.

새 공개 원본의 기존 `body_overflow` 공차 2px 검출값은 3068005 한컴 HWP/원본 HWPX 각각 3건, 3248143 HWPX 1건이다. 3068005 두 형식의 text-overlap은 각 1건이다. 최신 devel과 후보의 진단 JSON 전체가 동일하며 같은 경로별 IR 및 overflow-cell probe TSV도 동일하다. 기존 표본의 한도는 변경하지 않고 신규 입력의 해당 행을 등록했다. [검출 좌표·쪽·입력 해시·기준과 후보](../assets/issues-oldest-batch29-20261224/new-sample-ratchet-comparison.json).

## 로컬 검증

- 최소 글꼴 격리 Mac nextest 15,956건 전부 통과(43 skip), 원 PR의 환경 관련 실패 3건도 통과했다. 추가 컴파일 전용 글꼴 예외는 저장소에 있는 기존 HappinessSansVF 테스트 fixture 하나이며 개인 설치 글꼴은 접근 차단했다. [최소 환경](../assets/issues-oldest-batch29-20261224/minimal-font-focused.json).
- fmt, Native/WASM Clippy, workspace build/all-targets Clippy, suite/tier 정책 검사를 통과했다. Mac 호스트 release no-opt fresh WASM SHA-256 `10950d88cc9078a383b2481f83fffe84b9f6aacd8e6614ee4f17761d5596c5c5`. [실행 결과·해시](../assets/issues-oldest-batch29-20261224/local-validation.json).
- 추가 원본 커밋 후 코퍼스 래칫·보안 검사 91/91건 통과(신규 대상 16건 전달). 동일 격리 환경에서 명시적 테스트 글꼴 접근, 개인 글꼴 차단 및 `review_font_preflight.py isolated` 1건 통과.
- 별도 Skia renderer 변경 없이 직접 Native SVG·fresh WASM 출력 일치를 확인했다. 원 PR CI와 최종 통합 code head CI의 Native Skia 검사 모두 성공했다.

## 통합 CI

code head `97b15e9f81ba52353a83382ad39a004eeef60cb4`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/51469809841), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51469809698), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51469809975), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51469809891), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51469809955), [Print receipt](https://github.com/edwardkim/rhwp/actions/runs/51469809706), [최종 정책 판정](https://github.com/edwardkim/rhwp/actions/runs/51474063092) 모두 성공했다. 초기 Controller startup failure는 후속 완료 이벤트의 정확한 head 정책 판정으로 해소됐다. [검사 상태 기록](../assets/issues-oldest-batch29-20261224/code-ci.json).

## 후속 처리

최종 통합 head CI·병합 후 원 PR에 메인터너 보정과 속성 대조 증적을 담은 리뷰를 게시하고 reviewer 요청을 정리해 종료한다. 원 PR이 연결한 다른 저장소의 문서 이슈 번호를 edwardkim/rhwp의 동일 번호 이슈에 연결하지 않는다.
