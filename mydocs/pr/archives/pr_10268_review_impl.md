# PR #10268의 수식 공유와 인쇄 보완 계획

## 검토 경로

```text
base route: maintainer_general.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md, multi_pr_update_branch.md
loaded documents: pr_review_workflow.md, pr_review/README.md, maintainer_general.md, intake_and_review.md, local_validation.md, visual_fixture_evidence.md, multi_pr_update_branch.md, review_template.md
current head: #10268 738c710f250fd1cc6ea48b894a534c084cba8d5a, #10278 bac19fa6bf4f16efed85d259e4623fe7ff45e528
```

## 근거와 범위

- 두 원 PR은 turbobit 님이 #10177에서 미주 재생을 개선한 #10249와 #10255를 이어서 제출했다. 두 건 모두 검토자로 edwardkim을 지정하고 API에서 확인했다. 기준은 `4c254ee93fe4cd28c96742464eab5288fca3aaaa`이다.
- #10268 개별 병합 트리 `386cb188792423469696e49d09d585518225d6d2`에서 #10277로 추가된 #10260의 화살표 확대 검사 `paint_scaled`가 컴파일되지 않는다. 기존 SVG와 상자 값을 그대로 넣는 두 필드에서 각각 E0308이 발생했다. 동일 조건의 기준판은 통과했다. 새 타입으로 맞춘 복사본도 타입 검사를 통과했다.
- 기존 Rust 외부 코드가 `EquationNode`의 두 필드를 값으로 꺼내 `(String, LayoutBox)`로 반환하면 같은 타입 오류가 두 건 발생한다. 참조로 읽는 예제는 양쪽 모두 통과했다. 메인테이너가 공개 타입 변경을 수용하고 로컬 보완을 승인했다.
- 구형 HFT 한 줄의 기준선을 조정하는 `publish_original_hft_print_line`은 한컴 2024 인쇄 레이어를 발행할 때 모든 수식에 호출된다. 원 PR은 조정 여부를 읽기 전에 공유 상자를 분리한다. 구형 한 줄과 논리 프레임을 확인한 후 실제 값을 갱신할 때만 분리한다. SVG 조각도 같은 원점에서 다시 만든다. 측정, 줄 선택, 글꼴, 인쇄 좌표는 유지한다.

## 실행 순서와 판정

1. 두 원본을 순서대로 병합해 커밋을 보존한다. #10278의 미주 이어 하기 판정과 검사 전용 공개 함수의 영향은 별도 검토한다.
2. #10268에서 수식 배치 상자의 복제 시점을 조정하고 화살표 검사 생성자와 미배포 변경 안내를 보완한다. 기존 회귀의 판정 조건을 유지한다.
3. 같은 수식이 인쇄 단계에서 갱신되지 않으면 원래 상자를 공유하는지 직접 검사한다. 열기 전후 트리와 인쇄 출력, 미주 이어 하기, 한컴 인쇄 대조, 신규 검사에 쓰인 원본의 전쪽 측정 근거를 기록한다.
4. 이 소스에서 격리한 최소 글꼴로 집중·전체 회귀와 Native Skia 검증을 하고 lint 및 최적화한 WASM을 확인한다. 두 원본의 CI와 로컬 보완 결과를 구분한다. 새로운 하락, 누락 또는 필수 검증 실패가 있으면 제출을 보류한다.
5. 이번 결정은 로컬 보완과 재검증 범위다. 기존 판정과 다른 수용 결정 및 원격 작업은 검토 결과를 공유한 뒤 진행한다.
