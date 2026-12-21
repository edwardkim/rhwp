# rhwp v0.9.3 — 대형 문서 편집과 표 크기 조절

## [0.9.3]

긴 문서에서 글을 입력하고 지울 때 보이는 쪽이 더 빨리 갱신됩니다. 표 전체를 손잡이로 조절할 수 있고, 그림과 글자 서식을 저장한 뒤 다시 열 때의 차이를 줄였습니다.

### Studio와 문서 편집

- F5로 선택한 셀 블록을 복사할 때 표 서식을 보존합니다. 그림을 끌면 이동할 위치를 미리 보여 주고 마우스를 놓을 때 위치를 반영합니다. [#10545](https://github.com/edwardkim/rhwp/pull/10545) · [#10552](https://github.com/edwardkim/rhwp/pull/10552)
- CLI의 `rhwp edit replace-image`와 MCP의 `hwp_replace_image`로 그림 틀을 유지하면서 비트맵을 교체할 수 있습니다. 글상자 안 중첩 표와 한 칸짜리 중첩 표의 바깥 테두리도 더 정확하게 표시합니다. [#10552](https://github.com/edwardkim/rhwp/pull/10552)
- 긴 문서의 본문을 편집할 때 필요한 구간부터 조판합니다. 입력이나 삭제로 줄이 쪽 경계를 넘으면 화면에 보이는 다음 쪽과 캐럿도 함께 갱신합니다. [#10174](https://github.com/edwardkim/rhwp/pull/10174) · [#10195](https://github.com/edwardkim/rhwp/pull/10195)
- 표 개체의 손잡이를 끌어 표 전체의 크기를 바꿀 수 있습니다. 표 칸 안에서는 단을 나누거나 번호를 새로 시작할 수 있습니다. [#10518](https://github.com/edwardkim/rhwp/pull/10518) · [#10158](https://github.com/edwardkim/rhwp/pull/10158)
- 글상자를 그린 직후 글을 입력할 수 있습니다. 이전 글상자의 선택이 남아 Backspace로 내용이 삭제되던 문제도 고쳤습니다. [#10354](https://github.com/edwardkim/rhwp/pull/10354)

### 조판과 저장

- 한글 2024에서 열기 암호를 설정한 HWP의 구역 수와 쪽·각주·미주·그림·표·수식 시작 번호를 올바르게 읽습니다. HWP로 다시 저장할 때 캐럿 위치도 제자리에 기록합니다. [#10556](https://github.com/edwardkim/rhwp/pull/10556)
- 차트 데이터를 편집할 때 빈 행과 제목을 보존합니다. HWP를 편집해 저장하면 미리보기도 갱신됩니다. 본문에 떠 있는 표의 쪽 이월을 개선하고 HWPX로 저장할 때 글맵시 설정을 보존합니다. [#10561](https://github.com/edwardkim/rhwp/pull/10561)
- 누적 세로 막대형 차트에서 계열을 삭제하면 남은 값에 맞춰 세로축 눈금을 조정합니다. 표 옆의 글줄 배치와 목록 문단의 범위 삭제 동작도 개선했습니다. [#10562](https://github.com/edwardkim/rhwp/pull/10562)
- 쪽에 걸친 표의 칸 경계와 병합 행 높이를 보존하고, 이어지는 표 조각 안에서 그림과 글을 배치하는 방식을 개선했습니다. [#10218](https://github.com/edwardkim/rhwp/pull/10218) · [#10200](https://github.com/edwardkim/rhwp/pull/10200)
- 미주를 다시 맞출 때 앞서 계산한 문단과 수식 정보를 재사용합니다. 원래 수식 글꼴이 없어도 관계 화살표가 보이도록 보완했습니다. [#10234](https://github.com/edwardkim/rhwp/pull/10234) · [#10255](https://github.com/edwardkim/rhwp/pull/10255) · [#10297](https://github.com/edwardkim/rhwp/pull/10297) · [#10260](https://github.com/edwardkim/rhwp/pull/10260)
- HWP와 HWPX를 오갈 때 가운데 선과 이중 물결 밑줄·취소선이 유지되도록 수정했습니다. [#10434](https://github.com/edwardkim/rhwp/pull/10434)

### 개발자와 배포

- Flutter 바인딩에서 첫 표 만들기, 떨어진 셀의 서식 지정, 첫 입력을 시험할 수 있습니다. 이 예제는 앱 개발자가 참조할 연동 경로를 보여줍니다. [#10469](https://github.com/edwardkim/rhwp/pull/10469)
- GitHub Release의 CLI 패키지 대상에 Windows ARM64를 추가했습니다. [#10040](https://github.com/edwardkim/rhwp/pull/10040)
- 네이티브 Rust 빌드에서 웹 글꼴 다운로드를 제어하는 `native-webfont-download` 기능을 추가했습니다. 기본값은 켜짐입니다. 오프라인 앱은 `default-features = false`로 설정하고 필요한 기능만 다시 선택할 수 있습니다. [#10560](https://github.com/edwardkim/rhwp/pull/10560)
- 이번 버전의 Rust 패키지는 `rhwp 0.9.3`, `rhwp-contracts 0.1.1`, `rhwp-ooxml-chart 0.1.3`입니다. Rust 1.93.1 이상이 필요합니다. 설치 가능한 버전은 배포 채널마다 다를 수 있습니다.

### Rust API 호환성

- [#10268](https://github.com/edwardkim/rhwp/pull/10268)에서 미주를 다시 조판할 때 수식 데이터를 매번 복제하던 비용을 줄였습니다.
  `rhwp::renderer::render_tree::EquationNode`의 공개 필드 `svg_content`는 `String`에서 `Arc<str>`로,
  `layout_box`는 `LayoutBox`에서 `Arc<LayoutBox>`로 변경됩니다. 두 필드의 직렬화 형식은 유지합니다.
  노드를 직접 생성하는 코드는 기존 값에 `.into()`를 적용하세요. 읽을 때는 `.as_ref()`로 참조를 얻을 수 있습니다.
  노드 하나의 배치 상자를 수정할 때는 `std::sync::Arc::make_mut(&mut node.layout_box)`를 사용하세요.
  노드를 소비해 소유 값이 필요한 경우에는 `node.svg_content.to_string()`과
  `std::sync::Arc::unwrap_or_clone(node.layout_box)`를 사용할 수 있습니다.

### 기여자

v0.9.2 이후 기능 마감 커밋 `25036b860d62d9ab1fa9a55805fe1931296e90f5`까지 [#10552](https://github.com/edwardkim/rhwp/pull/10552)·[#10556](https://github.com/edwardkim/rhwp/pull/10556)·[#10561](https://github.com/edwardkim/rhwp/pull/10561)·[#10562](https://github.com/edwardkim/rhwp/pull/10562)를 포함한 1,535개 커밋의 저자·공동 저자와 PR 기록을 대조했습니다. 기여해 주신 25명께 감사드립니다. Dependabot의 의존성 갱신은 별도로 기록했습니다.

<!-- release-contributors:v0.9.3:start -->
- @anthem82
- @ArcSolver
- @chrisryugj
- @edwardkim
- @holelung
- @jangster77
- @johndoekim
- @jwgo
- @leonardcl
- @liberlate2025-dotcom
- @mailiam
- @marsimon
- @melodysdreamj
- @oksure
- @pblsketch
- @planet6897
- @postmelee
- @qetqet910
- @realsigridjin
- @RionHwang0
- @sacru2red
- @semanticist21
- @seo-rii
- @sergiobuilds
- @turbobit
<!-- release-contributors:v0.9.3:end -->

[기여자 원장](https://github.com/edwardkim/rhwp/blob/v0.9.3/mydocs/tech/investigations/release-v0.9.3/contributor-ledger.json)
