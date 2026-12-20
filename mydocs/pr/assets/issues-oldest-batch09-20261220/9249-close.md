최신 `devel` (`98bac0608836f49db8719ac246f0b80b17f98f6c`)의 Native CLI로 제보하신 두 원본을 다시 검증했습니다. 첫 문단에 `가`를 입력하여 HWP로 저장하고, 저장본을 다시 열어 `나`를 입력하여 두 번째 HWP로 저장했습니다. CFB 스트림의 원본·첫 저장·두 번째 저장 바이트를 직접 대조했습니다.

| 스트림 | mix-shape-01.hwp | tac-case-001.hwp |
|---|---:|---:|
| `\005HwpSummaryInformation` | 465B 동일 | 457B 동일 |
| `DocOptions/_LinkDoc` | 524B 동일 | 524B 동일 |
| `Scripts/DefaultJScript` | 136B 동일 | 16B 동일 |
| `Scripts/JScriptVersion` | 13B 동일 | 13B 동일 |

두 저장 단계 모두 8/8 스트림이 원본과 SHA-256까지 일치했습니다. 현재 [추가 스트림 수집](https://github.com/edwardkim/rhwp/blob/98bac0608836f49db8719ac246f0b80b17f98f6c/src/parser/mod.rs#L1885)과 CFB 직렬화 경로의 보존 동작으로 제보한 결함은 재현되지 않아 종료하겠습니다. 재현 자료를 제공해 주셔서 감사합니다.
