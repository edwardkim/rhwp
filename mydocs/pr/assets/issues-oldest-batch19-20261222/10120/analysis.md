# #10120 문서의 글자 위치에 그림 삽입

기존 `edit insert-image`는 용지 좌표를 직접 지정해야 했다. 같은 템플릿에서도 문단 위치가 바뀌거나 한컴 서명 PUA 문자를 사용하면 호출자가 글자 경계를 따로 계산해야 했다. 실제 RenderTree의 TextRun과 글리프 전진 위치를 조회해 한 줄 안의 글자 범위와 중심을 구한다. 모양이 다른 연속 run과 검증된 한컴 PUA 표시 문자열도 함께 검색한다. 일치 후보가 없거나 여러 개인 경우 후보 좌표를 포함한 인자 오류를 반환하고 `--occurrence`는 0부터 시작한다. 용지 좌표 인자와 혼용하면 오류로 종료한다.

그림은 가장 가까운 본문 문단을 앵커로 사용하며 용지 기준 글 앞으로 배치한다. 기존 좌표 지정 호출의 Square 배치 계약을 유지한다. CLI와 MCP `hwp_insert_image`에서 같은 기능을 제공한다. 원래 요청의 예시인 일반 문자열, 혼합 서식 run, 한컴 서명 PUA를 집중 회귀에서 확인했고 HWP와 HWPX 재열기 전후의 글자 경계 및 삽입 그림 중심도 검사했다.

실제 합성 양식 `samples/issue10120/form.hwp`, `form.hwpx`에 본문 `담당자: 이름 (인) {{로고}}`와 표 칸의 `사진 붙이는 곳`, 일반 `(인)`·U+F012B를 넣었다. 아래 CLI로 표 칸의 글자와 그림 중심을 맞췄다. 기존 저장소의 `samples/images/moogung.jpg`를 사용한다.

```sh
rhwp edit insert-image samples/issue10120/form.hwp --image samples/images/moogung.jpg --at-text '사진 붙이는 곳' --width 1800 --height 1800 -o samples/issue10120/form-edited.hwp --json
```

각 포맷의 입력 및 편집 후 파일을 Hancom PDF로 직접 인쇄했다. HWP는 한컴 2020, HWPX는 한컴 2024를 사용했다. 모든 파일은 한 쪽이며 Native 및 fresh WASM 모두 raw 실루엣 100.00%였다. review PNG에서 표의 안내문 위에 그림이 겹치고 나머지 글자 및 표 구조가 보존됨을 직접 확인했다.

| 입력 | Native | fresh WASM |
| --- | ---: | ---: |
| HWP 원본 | 100.00% | 100.00% |
| HWP 편집 후 | 100.00% | 100.00% |
| HWPX 원본 | 100.00% | 100.00% |
| HWPX 편집 후 | 100.00% | 100.00% |

[Native HWP](native/form-edited-hwp/review_001.png) · [Native HWPX](native/form-edited-hwpx/review_001.png) · [WASM HWP](wasm/form-edited-hwp/review_001.png) · [WASM HWPX](wasm/form-edited-hwpx/review_001.png) · [검증 기록](validation.json) · [독립 Print 작업](pdf-results.json) · [입력 해시](source-sha256.txt).

검증 시점의 native와 WASM은 해당 기능 코드를 작업 트리에 포함한 빌드다. 공식 기록의 Git head는 기능 커밋 직전 또는 #7881 자료 정정 커밋이며, 출력 생산자의 해시를 별도 기록했다. 통합 최종 head의 전체 회귀 및 보호문서 검증은 별도로 진행한다.

## 전체 회귀의 패스스루 분류 보완

최종 전체 nextest에서 #2724의 `classification_drift_is_blocked`가 새 공개 `insert_picture_overlay_native`를 미분류 뮤테이터로 검출했다. 신규 진입점은 인수의 배치 기준을 설정하여 기존 `insert_picture_native_anchored`에 위임한다. 이 구현은 본문 및 셀 경로의 `section.raw_stream = None`과 이미지 자원 등록 경로를 사용한다. 기존 `insert_picture_native`, `insert_picture_in_cell_native`와 같은 `DelegatesTo` 계약을 분류 표에 추가한다. 저장 무효화 규칙이나 제품 구현 및 시각 결과의 기대값은 바뀌지 않는다. 기존 #2724의 위임 대상 실제 무효화 검사와 분류·원장·미사용 분류 검사를 재실행한다.
