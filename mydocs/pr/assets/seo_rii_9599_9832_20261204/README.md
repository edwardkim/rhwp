# seo-rii 기여 PR 통합 검증

2026년 12월 4일 `upstream/devel` `bf6a2bea11d27b4758e54f4da51176312b469fca`에서 검토했다.
[체리픽 기록](integration-identity.json)의 코드 후보는 `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4`다.
원 PR 14개의 36개 커밋을 적용해 누적 병합 시뮬레이션에서 얻은 트리와 일치함을 확인했다.

[PR #9795](https://github.com/edwardkim/rhwp/pull/9795)는 Draft 상태로 접수해 다른 대상 PR과 동일하게 통합 검증했다.
[PR #9599](https://github.com/edwardkim/rhwp/pull/9599)의 모바일 앱은 원 PR에서 관리한다.
공용 변경은 #9795와의 병합 트리 대조에서 일치했으며 해당 후보에서 검증한다. [#9599 병합 범위 대조](pr9599/scope.json)

| 원 PR | 검증 근거 |
| --- | --- |
| #9795 | [통계청 원본 26쪽](pr9795/original-comparison.json), [16쪽 글꼴 전진폭 차이](pr9795/p016-poppy-metrics.json), 중첩 도형·표 테두리 Native 및 fresh WASM |
| #9812 | 한컴 2024 Print 재출력 및 탭·수식의 실제 Studio 두 백엔드 PNG |
| #9813 | HWP·HWPX의 Direct PDF 채우기 무늬 출력, 각각 98.14% |
| #9814 | 글상자 인쇄 범위의 겹침 진단 Native 회귀 |
| #9815 | 티베트어·미얀마어 공개 글꼴 실제 Native Skia 회귀 |
| #9816 | [Print 색 표본 72개 재측정](pr9816/hancom-print-colors.json) |
| #9822 | 원뿔형 Print 6쪽의 [Native 각도별 색](pr9822/native-angle-colors.tsv) 및 Native/fresh WASM TSV |
| #9823 | [Linux 오프라인 한글 잉크](pr9823/word-probes.json)와 [부록 25쪽 TSV](pr9823/appendix-offline-candidate.tsv) |
| #9824 | SVG·PDF 명조 대체 및 출력에 포함된 글꼴 프로그램 회귀 |
| #9825 | [동일 트리에서의 해시와 CPU 시간](pr9825/fingerprint-cpu.json) |
| #9827 | 그룹의 장치 행렬 조회 및 화면·인쇄 PNG 대조 |
| #9828 | Native 준비 페이지의 내부·경계 교차·외부 영역 RGBA 회귀 |
| #9831 | 연속 런의 스타일·글꼴 후보 순서와 실제 Native 출력 회귀 |
| #9832 | 같은 family로 등록한 별개 CFF 프로그램의 실제 렌더 출력 회귀 |

## 로컬 회귀

[전체·Native Skia·Studio·빌드 및 lint 결과](local-validation.json)

## 보호 문서

Native와 fresh WASM에서 23개 조건씩 2,023쪽을 정본 TSV와 페이지별로 비교했다. 총 4,046쪽에서
공식 두 자리 표시값의 하락과 상승은 각각 0쪽이다.
[보호문서 검증 결과](protection/protection-validation.json) · [Native TSV](protection/native-comparison.tsv) · [fresh WASM TSV](protection/wasm-comparison.tsv)

## #9795 원본 16쪽

같은 2024 Print 기준과 저장본 조판 세대 `--compat 2022`를 적용했다. 16쪽의 Native·fresh WASM raw
실루엣 표시값은 양쪽 모두 97.60%다. 동일 backend에서 `devel`과 후보 PNG는 바이트가 일치한다.
한컴 PDF의 TrueType `HCI Poppy`와 설치된 CFF `HMEPO.otf`의 글자 폭을 직접 확인했다.
`U+0032`의 전진폭은 각각 0.57421875em과 0.498em이다. 두 프로그램에서 대응되는 41개 문자의
전진폭이 다르다. [Print와 설치 글꼴 비교](pr9795/p016-poppy-metrics.json)
