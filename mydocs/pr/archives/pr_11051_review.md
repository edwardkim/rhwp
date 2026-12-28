# PR #11051 검토 — 통합: 표·그림의 쪽 나눔, 수식 기준선과 편집 후 줄 나눔 개선 및 의존성 갱신 14건

## 최종 판정

**메인터너 보정 후 승인**. jangster77이 제출한 [#11051](https://github.com/edwardkim/rhwp/pull/11051)의 검증 커밋 [`fe50c332f7`](https://github.com/edwardkim/rhwp/commit/fe50c332f78470a53f165a3b5d2cb5a204a461d8)를 devel에 병합했다. [병합 커밋](https://github.com/edwardkim/rhwp/commit/8cf0aea6dc965f1263249a4dbb7adf6033e1657d)은 `8cf0aea6dc965f1263249a4dbb7adf6033e1657d`이다. [구현 검토](pr_11051_review_impl.md) · [원본과 적용 커밋](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/picked.tsv) · [원 PR별 검사](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/source-ci.tsv)

|원 PR|검토 범위|원본 head|최종 판정|
|---|---|---|---|
|[#11005](https://github.com/edwardkim/rhwp/pull/11005)|수식과 글자처럼 취급하는 표의 기준선|[`40200ee56b`](https://github.com/edwardkim/rhwp/commit/40200ee56b291da1816cb6acfe69095601f02e5f)|[승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/archives/pr_11005_review.md)|
|[#11008](https://github.com/edwardkim/rhwp/pull/11008)|칸 첫 문단의 앞 글줄과 안쪽 표의 시작 위치|[`7813d703fb`](https://github.com/edwardkim/rhwp/commit/7813d703fb718f5762618dd860228ebd20feb7ae)|[승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/archives/pr_11008_review.md)|
|[#11010](https://github.com/edwardkim/rhwp/pull/11010)|표 속성 편집 후 줄 다시 나누기|[`93ccc7d4c4`](https://github.com/edwardkim/rhwp/commit/93ccc7d4c4faf1f1c38481889f30245219c52dae)|[승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/archives/pr_11010_review.md)|
|[#11011](https://github.com/edwardkim/rhwp/pull/11011)|OLE 순서도의 클립과 새 쪽의 표|[`22f64892b4`](https://github.com/edwardkim/rhwp/commit/22f64892b4a12ab1d1c81a9ff362766895ed77d4)|[승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/archives/pr_11011_review.md)|
|[#11014](https://github.com/edwardkim/rhwp/pull/11014)|빈 행의 쪽 배치와 차례의 오른쪽 탭|[`1cf86cdc63`](https://github.com/edwardkim/rhwp/commit/1cf86cdc636d4cf4b637347e38f2dbc028f70472)|[승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/archives/pr_11014_review.md)|
|[#11017](https://github.com/edwardkim/rhwp/pull/11017)|쪽을 여는 표·그림과 칸 안 저장 줄의 경계|[`416e7bb427`](https://github.com/edwardkim/rhwp/commit/416e7bb427b86e2dc9d8a99108ed48719cd03638)|[메인터너 보정 후 승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/archives/pr_11017_review.md)|
|[#11027](https://github.com/edwardkim/rhwp/pull/11027)|Studio Vite 8.4.4 → 8.4.6|[`d1bb3de867`](https://github.com/edwardkim/rhwp/commit/d1bb3de8675519bf9581c4d11055fe503005db84)|[승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/integration.md)|
|[#11028](https://github.com/edwardkim/rhwp/pull/11028)|Anthropic SDK 1.22.0 → 1.25.0|[`b7205a82ff`](https://github.com/edwardkim/rhwp/commit/b7205a82ffe53c8f15319474e48a00262bfbb087)|[승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/integration.md)|
|[#11029](https://github.com/edwardkim/rhwp/pull/11029)|Chrome 확장 Vite 8.4.4 → 8.4.6|[`92844d6210`](https://github.com/edwardkim/rhwp/commit/92844d6210062f38f092931c3a6cfdeb4f492bd4)|[승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/integration.md)|
|[#11030](https://github.com/edwardkim/rhwp/pull/11030)|Swatinem/rust-cache df37377 → 770a414|[`88d3b9f124`](https://github.com/edwardkim/rhwp/commit/88d3b9f124f1ef20193fd1742aa0e7c216414b1b)|[승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/integration.md)|
|[#11031](https://github.com/edwardkim/rhwp/pull/11031)|@noble/hashes 2.5.0 → 2.5.1|[`38478128cd`](https://github.com/edwardkim/rhwp/commit/38478128cdb589ede634972b594c3ac288548291)|[메인터너 보정 후 승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/integration.md)|
|[#11032](https://github.com/edwardkim/rhwp/pull/11032)|actions/upload-artifact 7.0.1 → 7.0.2|[`f7fc606972`](https://github.com/edwardkim/rhwp/commit/f7fc606972b6e6608f9d905a5995f6349322421d)|[승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/integration.md)|
|[#11033](https://github.com/edwardkim/rhwp/pull/11033)|taiki-e/install-action 2.91.3 → 2.91.8|[`8df4335f69`](https://github.com/edwardkim/rhwp/commit/8df4335f69c50162e07b9277d4d45cdede9144ec)|[승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/integration.md)|
|[#11034](https://github.com/edwardkim/rhwp/pull/11034)|softprops/action-gh-release 3.0.6 → 3.1.1|[`a95e46bd41`](https://github.com/edwardkim/rhwp/commit/a95e46bd41997b2e367530025d55f90bf47ca7e8)|[승인](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/integration.md)|

## 검증 범위

- 기여자 PR 6건을 먼저 검토하고 Dependabot 8건을 더했다. 원 기여의 조판과 편집 코드를 수용했고, [잠금 파일 충돌과 증적 줄 끝](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/integration.md)을 보정했다.
- [로컬 회귀와 실제 브라우저](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/README.md)에서 관련 37건과 전체 nextest 16,409건이 통과했다. 전체 43건은 건너뛰었다. Native Skia 4,260건, Studio 3,112건, 확장 6건이 통과했다. Studio의 일부 문서는 기준판과 후보 모두 Canvas2D로 전환됐다.
- [한컴 인쇄본 대조](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/matched.tsv) 18종 368쪽의 최저 판정은 Native 98.44%, fresh WASM 98.55%였다. 각 문서의 쪽수와 [대표 이미지](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/images.md)를 확인했다. 원 PR과 조건을 맞춰 재측정한 468건은 같은 점수다. [보호 문서](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/protected.tsv) 24종의 5,264개 값은 정본과 같다.

## GitHub Actions

[전체 CI](https://github.com/edwardkim/rhwp/actions/runs/52227633678)와 제출 head의 검사 결과는 성공 34건, 조건부 생략 7건, 중립 0건이다. [초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/52227632436)은 작업을 만들지 못했다. 같은 head의 [후속 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52230933152)가 성공한 뒤 병합했다.

[실행 시간 자료 갱신](https://github.com/edwardkim/rhwp/actions/runs/52231083515)에서 sourceMergeSha가 병합 커밋과 같고 published가 true임을 확인했다. [게시 커밋](https://github.com/edwardkim/rhwp/commit/c36b1574789d21c249b726c1b05d9db8b5da118b)에 반영됐다.

## 후속 처리 범위

워크플로 변경을 포함해 옵션 2로 검토·오늘 할 일만 별도 반영한다. [devel 병합 후 자동 종료 작업](https://github.com/edwardkim/rhwp/actions/runs/52231083569)으로 아래 11건이 닫혔다. 이슈별 검증 결과를 추가한다. 외부 문서 이슈는 참조만 했다.

[#10969](https://github.com/edwardkim/rhwp/issues/10969) · [#10984](https://github.com/edwardkim/rhwp/issues/10984) · [#10985](https://github.com/edwardkim/rhwp/issues/10985) · [#10986](https://github.com/edwardkim/rhwp/issues/10986) · [#10988](https://github.com/edwardkim/rhwp/issues/10988) · [#10997](https://github.com/edwardkim/rhwp/issues/10997) · [#10999](https://github.com/edwardkim/rhwp/issues/10999) · [#11000](https://github.com/edwardkim/rhwp/issues/11000) · [#11001](https://github.com/edwardkim/rhwp/issues/11001) · [#11002](https://github.com/edwardkim/rhwp/issues/11002) · [#11003](https://github.com/edwardkim/rhwp/issues/11003)

원 PR 14건의 검토 결과와 관련 증적을 개별로 전달하고 종료를 확인한다. 병합한 검토 브랜치와 전용 산출물만 정리한다.
