# #10538 병합 후 기능 보존과 증적 재사용

검증 base `b30feff5b3c7ffaef22ae8ac99fffd17171d5a76` 이후 #10538이 `11a7422a49fb81b328bb68c41501e167b6873a07`로 병합됐다. 이를 최신 base로 변경했다.

리베이스 중 충돌한 파일은 `rhwp-studio/e2e/MANIFEST.md` 하나다. upstream의 표 손잡이 #10403 행과 후보에서 추가한 기존 미등재 #3415·#7623 행을 모두 보존했다. 전체 E2E 원장 228개와 파일 228개의 일치를 검사했다. 12개 replay commit 중 11개는 range-diff에서 동일하며, 1개는 이 목록의 문맥만 변경됐다.

[SHA와 read path 대조](rebase-10538-read-path-audit.json) · [선행/리베이스 commit 매핑](cherry-pick-map.json).

#10538은 표 개체 크기 조절 명령, WASM API와 Studio의 표 손잡이 상태/마우스/키보드 경로를 변경한다. 이전 검증 후보와 현재 후보 사이의 렌더러·파서·모델·직렬화기·렌더 조회·HWPJSON 변환·시각 판정·글꼴 공급·주장 원본/PDF·보호 정본의 diff는 없다. 따라서 앞서 샘플 전체와 보호 전쪽에서 측정한 증적을 이미 증명한 source에 연결해 재사용한다. 최신 후보의 실제 출력은 주장 경계와 붙여넣기 저장본의 대표 쪽에서 다시 확인한다. 추가된 표 조절 API는 크기 보호와 무변경 조작, 실제 손잡이 끌기 및 취소·Undo의 보존을 집중 확인한다.

## 재검증 결과

- 최신 후보의 최소 글꼴 집중 회귀 25건, 실패 0건. 표 조절 13건과 붙여넣기 및 현재 조판 회귀가 포함된다.
- 새 Native·fresh WASM에서 자영업 보고서 69·113·114쪽과 후보 HWPX 저장본 4쪽을 모두 다시 출력했다. 두 backend 14개 PNG의 해시가 이전 출력과 같다. 기존 저장본 1쪽의 미달 종료 상태도 같았다.
- 실제 Studio에서 upstream 표 손잡이 크기 증가, Undo·Esc, 크기 보호 및 무변경 검사와 후보 붙여넣기·HTML 폴백을 통과했다. 반복 저장 XML 파일 12개 해시가 앞선 검사와 같았다. Studio 단위 3,000건, 빌드, E2E 원장 228개, fmt·Clippy Native/WASM 모두 통과했다.
- [최신 대상 검증 JSON](local-validation.json) · [실제 표 크기 조절 화면](table-handle-rebase.png).
- 이후 devel의 `1ce902cd261f922cfb3064e5f3f3ccd20e41b6cf`는 #10538 후속 문서·증적 변경만 있으며 보호 기준과 제품 코드에 diff가 없다. merge-tree 충돌 0건으로 기존 검증을 재사용한다.
