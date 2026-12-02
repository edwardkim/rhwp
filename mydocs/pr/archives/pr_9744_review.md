# PR #9744 자체 검토 — Direct PDF의 한컴 글머리표 검색과 복사

## 최종 판정

**승인.** 코드 head `f9fa128550238ab05348d1e52593d300b92e303d`에서 한컴 글머리표의 표시와 검색 결과, 임베딩 권한 처리, 필수 CI를 확인했다. 이 기록을 포함한 최종 head의 필수 검사와 병합 가능 상태를 병합 전에 확인한다.

## 접수 정보

| 항목 | 확인값 |
| --- | --- |
| 작성자와 검토 경로 | `postmelee`의 collaborator self-review |
| PR과 base | [PR #9744](https://github.com/edwardkim/rhwp/pull/9744), `devel` |
| 코드 head와 제출 base | `f9fa128550238ab05348d1e52593d300b92e303d`, `fc1121218c3d59b171f249f8c2b8c79f7d85f873` |
| 해결 범위 | [이슈 #9718](https://github.com/edwardkim/rhwp/issues/9718), 상위 [이슈 #9712](https://github.com/edwardkim/rhwp/issues/9712) |
| 코드 검토 시점 | Open, 병합 가능, 지정된 reviewer 없음 |

## 구현 검토

Direct PDF는 한컴 Wingdings 글머리표 `U+0F09F`의 기존 외곽선을 그대로 그리고 같은 위치에 표준 글머리표 `U+2022`의 검색용 텍스트를 기록한다. 검색용 글꼴은 해당 문자의 글리프와 PDF 임베딩 조건을 모두 확인한 뒤 선택한다. 글리프를 찾지 못하는 경우에도 원래 외곽선은 보존한다. 변경은 Direct PDF 재생에 한정되며 문서의 줄 구성, 쪽 나눔, 화면의 글리프를 바꾸지 않는다.

## 검증 근거

- [HWP 재현 원본](../../../samples/pua-test.hwp)의 SHA-256은 `592e00e3e8bc72afef829fd71a13cbc340bff3770425b9d1ee025afc1e1649fa`이다. [독립 한컴 Print PDF](../../../samples/pua-test.pdf)의 SHA-256은 `a5bb87b3c79c01dd295d6658e2c3f748f447489c957803e0cb57a044496d905c`이다.
- 같은 줄에서 기존 Direct PDF가 누락한 글머리표가 변경 후 `•`로 추출됐다. 앞뒤 문자를 확인했고, 96 DPI의 변경 전후 1쪽 래스터 SHA-256이 `1da55cd170c4fea1caaca20f142cbf3221ada35a4f1e7cf638e819039da99049`로 일치했다. 한컴 Print의 글머리표 모양도 확인했다.
- 임베딩 허용 글꼴은 PDF 글꼴 목록에 나타났다. 임베딩 제한 글꼴은 목록에서 제외됐으며, 이 경우에도 허용된 대체 글꼴에서 `U+2022`를 추출했다.
- fmt, Native·WASM Clippy, workspace 빌드와 all-targets Clippy, 테스트 suite manifest를 통과했다.
- 최소 글꼴 macOS에서 `release-test` 14,389건이 통과하고 45건이 건너뛰어졌다. Native Skia 라이브러리 4,035건과 통합 모듈 21개 195건을 통과했다. 이 중 Direct PDF 통합은 38건이다.

## 코드 head 원격 검사

[CI](https://github.com/edwardkim/rhwp/actions/runs/46740842567), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46740842401), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46740842247), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46740842280), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46740842293), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46740843007)가 같은 코드 head에서 통과했다. 코드 CI에 쓰인 base 이후에는 정본 글꼴 공급 매니페스트만 갱신됐으며, 최신 base와 병합한 트리에서 이 갱신과 기존 오늘할일 기록이 모두 보존되는 것을 확인했다.
