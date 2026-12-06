# seo-rii 기여 통합 검증

## 범위

- 기준 devel: `efa9c6fceb376de4a98d290fb27e308db02f24f7`
- 제품 검증 head: `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`
- 검토 대상: 원 PR 18개, 기능·테스트·문서 커밋 29개
- [원 커밋과 적용 커밋 대응](source-map.json)
- [플랫폼 앱 논의](platform/README.md)

## 원 PR 검토

| PR | 변경 | 검토 기록 |
| --- | --- | --- |
| [#9774](https://github.com/edwardkim/rhwp/pull/9774) | 장문서 Skia 타일 재방문과 캐시 해제를 측정 | [검토](../../archives/pr_9774_review.md) |
| [#9775](https://github.com/edwardkim/rhwp/pull/9775) | GPU 메모리 검증에서 두 타일의 소유자를 확인 | [검토](../../archives/pr_9775_review.md) |
| [#9776](https://github.com/edwardkim/rhwp/pull/9776) | Linux Skia 타일 두 개의 종료를 마지막 게시와 대조 | [검토](../../archives/pr_9776_review.md) |
| [#9777](https://github.com/edwardkim/rhwp/pull/9777) | 원뿔형 그라데이션의 Native·SVG 차이 재현 입력 추가 | [검토](../../archives/pr_9777_review.md) |
| [#9778](https://github.com/edwardkim/rhwp/pull/9778) | 합성 글꼴 판정 캐시의 원본 face와 보유 바이트 제한 | [검토](../../archives/pr_9778_review.md) |
| [#9781](https://github.com/edwardkim/rhwp/pull/9781) | 표 셀의 한글 입력과 캐럿 픽셀 반영 시간 측정 | [검토](../../archives/pr_9781_review.md) |
| [#9782](https://github.com/edwardkim/rhwp/pull/9782) | 반지름이 0인 호와 닫은 subpath 다음 호의 위치 복원 | [검토](../../archives/pr_9782_review.md) |
| [#9783](https://github.com/edwardkim/rhwp/pull/9783) | 일반 한글·영문 run의 shaping 글꼴 조회 생략 | [검토](../../archives/pr_9783_review.md) |
| [#9785](https://github.com/edwardkim/rhwp/pull/9785) | 일반 표 셀에서 점 채움용 글자 폭 계산 생략 | [검토](../../archives/pr_9785_review.md) |
| [#9790](https://github.com/edwardkim/rhwp/pull/9790) | 글리프 윤곽에서 퇴화한 호의 끝점 보존 | [검토](../../archives/pr_9790_review.md) |
| [#9791](https://github.com/edwardkim/rhwp/pull/9791) | 닫힌 하위 경로 다음 타원호의 시작점 복원 | [검토](../../archives/pr_9791_review.md) |
| [#9792](https://github.com/edwardkim/rhwp/pull/9792) | 편집 기호가 있을 때만 글꼴과 문자 위치 준비 | [검토](../../archives/pr_9792_review.md) |
| [#9793](https://github.com/edwardkim/rhwp/pull/9793) | 설치 글꼴에 없는 문단 끝 기호를 화면과 PDF에 표시 | [검토](../../archives/pr_9793_review.md) |
| [#9794](https://github.com/edwardkim/rhwp/pull/9794) | 글꼴 교체 시 굵기와 윤곽 판정 캐시의 크기 제한 | [검토](../../archives/pr_9794_review.md) |
| [#9796](https://github.com/edwardkim/rhwp/pull/9796) | 라오어 모음과 성조를 앞 글자에 결합 | [검토](../../archives/pr_9796_review.md) |
| [#9797](https://github.com/edwardkim/rhwp/pull/9797) | 시스템 글꼴 이름 조회와 후보 캐시 크기 제한 | [검토](../../archives/pr_9797_review.md) |
| [#9798](https://github.com/edwardkim/rhwp/pull/9798) | 내장 글꼴 이름의 대소문자에 따라 달라지는 글자 폭 수정 | [검토](../../archives/pr_9798_review.md) |
| [#9809](https://github.com/edwardkim/rhwp/pull/9809) | 시스템 글꼴 프로그램 형식 판정 캐시 크기 제한 | [검토](../../archives/pr_9809_review.md) |

## 검증 증적

- Native 보호 TSV 23조건·2,023쪽. 정본 표시값 하락 0쪽, 상승 0쪽. [쪽별 비교](protection/native-pages.tsv) · [실행 신원](protection/native-validation.json)
- 합성 경로의 붉은 호 복원, 라오어 음절 잉크 영역과 글꼴 이름 대소문자 대조. [Native 측정](claims/native-claim-comparison.json)
- 6쪽 원뿔형 채움은 Native와 fresh WASM의 기준·후보가 각각 픽셀 단위로 같았다. [정본 PDF 대조](claims/9777/paired-pages.tsv)
- 기울인 도형의 13가지 입력은 같은 Mac에서 devel과 후보의 Native·fresh WASM이 모두 같았다. Native의 원 PR head도 13쪽 모두 후보와 픽셀이 같았다. [현 devel과 비교](claims/9782/shape-pages-macos.tsv) · [원 head와 비교](claims/9782/shape-original-head-native.tsv)
- 문단 끝 기호 공급 글꼴은 원본 U+21B5 윤곽·전진폭과 일치한다. [글꼴 감사](claims/9793-font-audit.json)
- 공개 대조 문서 4종의 Native·fresh WASM 8조건이 정본 보호 검사를 통과했다. [문서별 결과와 TSV](protection/public-controls/receipt.json)
- Mac 최소 글꼴의 release-test 전체 회귀 14,454건 통과, 실패 0건, 45건 건너뜀. [실행 신원과 결과](default-nextest-validation.json)
- Mac Native Skia 라이브러리 검사 4,035건 통과. [실행 기록](native-skia-library-validation.json)
- fresh WASM 보호 TSV 23조건·2,023쪽. 정본 표시값 하락 0쪽, 상승 0쪽. [쪽별 비교](protection/wasm-pages.tsv) · [실행 신원](protection/wasm-validation.json)
- Native·fresh WASM의 공급과 실행 기록 150건에서 정본 제외 프로그램 0건. [공급 검사](protection/font-runtime-audit.json)
- GitHub Actions와 같은 Native Skia 통합 모듈 21개, 203건 통과. [모듈별 결과](native-skia-ci-modules.json)
- #9793의 소스 배포 목록에 문단 끝 기호 글꼴과 재생성 자료를 포함했다. 별도 소스 아카이브의 기존 10 MB 제한과 포함 파일 검증을 구분했다. [패키지 검증](claims/9793-package-source-correction.json)
- Native·WASM·workspace Clippy, workspace 빌드와 Rust suite·unit tier 정책 검사를 통과했다. [실행 기록](rust-build-lint-policy.json)
- 공개 Native worker에서 편람 383쪽과 보고서 195쪽의 대표 쪽을 두 번 방문했다. 재방문 타일 적중은 5회·3회이며 trim 후 두 문서 모두 보유량 0바이트다. [실측 기록](claims/9774-linux-long-document.json)
- 라오어 모음과 성조의 결합을 각 음절의 자음 몸통 기준으로 검증했다. Mac 최소 글꼴에서 공개 Native paint 11건을 통과했다. [잉크 경계](claims/9796/ink-attachment-check.json) · [회귀 검증](rust-validation.json)
- 중첩 표 HWP와 휴가 신청 HWPX에서 기준·후보를 각각 16회 새 프로세스로 열었다. 매회 여섯 음절을 확정해 리비전과 캐럿 RGBA를 대조했다. 두 문서 모두 음절별 캐럿 RGBA 해시가 같았다. [실행 원값](claims/9781-9785-linux-cell-typing.json)
