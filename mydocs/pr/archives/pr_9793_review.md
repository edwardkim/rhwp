# PR #9793 검토 — 설치 글꼴에 없는 문단 끝 기호를 화면과 PDF에 표시

## 최종 판정

**메인터너 보정 후 수용 가능 — 문단 끝 기호 공급과 소스 배포 범위의 로컬 검증 완료.** 원 PR에서 추가한 문단 끝 기호 글꼴이 소스 배포 아카이브에서 누락됐다. jangster77이 공급 목록과 재생성 자료를 추가해 아카이브의 실제 포함 항목 및 글꼴 재생성 해시를 확인했다. 10 MB 크기 검사는 기준과 후보 모두 기존 제한에 걸렸다. [소스 아카이브 대조](../assets/seo-rii-20261204/claims/9793-package-source-correction.json)

원 head `866cc9176affe35894bdead2942b2411e68c78d9`, 보정 `d99922c19e9f868164de4500fc6c99f806cbc60b`, 검토한 통합 head `da24ca417952db58f41ea27424a1d5abc84309a7`. 보정이 포함된 통합 PR을 병합 대상으로 삼는다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9793)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9793 · `seo-rii` · `devel` |
| 접수 당시 | 변경 7파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `866cc9176affe35894bdead2942b2411e68c78d9` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `c37f7a0ec60f6936ce3509b6da0d7b3e59fa421b` | `169efe8279aeb0422f7c7b1fd8d5b422a864b639` |
| `866cc9176affe35894bdead2942b2411e68c78d9` | `9941b5e1ad7506a1a5aea2bd73caa1fdc341b93c` |

## 검토 범위

설치 글꼴에 문단 끝 기호 U+21B5가 없는 경우, 파생 글꼴로 빈 문단의 기호를 그리는지 확인한다. 원본의 윤곽·문자맵·전진폭·OFL 고지와 패키지 포함 범위를 검토한다.

## 검증 결과

TTF는 단일 U+21B5 글리프를 공급한다. 원본 윤곽과 advance 604, 좌측 여백 115의 동일성을 확인했고, 생성 스크립트로 저장소 파일과 같은 SHA-256을 재현했다. [글꼴 감사](../assets/seo-rii-20261204/claims/9793-font-audit.json)

Native Skia에서 빈 문단에 본문 글꼴만 등록하고 시스템 관리자·family를 비운 실행에서도 문단 끝 기호를 켰을 때 잉크가 남고, 끄면 빈 픽셀이 유지됐다. [라이브러리 회귀](../assets/seo-rii-20261204/native-skia-library-validation.json)

메인터너는 보정 커밋 `d99922c19e9f868164de4500fc6c99f806cbc60b`에서 별도의 소스 배포 목록에도 새 글꼴, 생성 스크립트와 원본 WOFF2를 추가하고 `include_bytes!` 경로를 검증 목록에 등록했다. 보정 전 소스 아카이브에는 Rust 소비 코드만 있고 글꼴이 빠졌다. 보정 뒤 아카이브에서 꺼낸 자료로 같은 SHA-256의 글꼴을 재생성했다. 소스 패키지 계약 43건과 공개 글꼴 고지 검사도 통과했다. 전체 소스 사전 검사는 기준과 후보 모두 기존 10 MB 제한에서 중단됐다. [아카이브 대조](../assets/seo-rii-20261204/claims/9793-package-source-correction.json)

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. 문단 끝 기호의 실제 출력, U+21B5 파생 글꼴 생성 재현과 라이선스 근거를 연결한다.
