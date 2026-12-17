# 2026-12-17 외부 PR 10건 통합 검토

기준 `f585f7f4fae0d212b25858671fc8475d0bb698b9`, 최종 검증 코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`.

| 원 PR | 검토 판정 | 반영 범위 |
|---|---|---|
| [#10442](https://github.com/edwardkim/rhwp/pull/10442) | 승인 | 글 추출·훑기 각주/미주·그림 캡션 |
| [#10443](https://github.com/edwardkim/rhwp/pull/10443) | 승인 | 10607 점수 그림·표 흐름 |
| [#10444](https://github.com/edwardkim/rhwp/pull/10444) | 메인터너 보정 후 수용 가능 | GPU/Flutter Native 호스트 및 독립 Vulkan probe 잠금파일 |
| [#10446](https://github.com/edwardkim/rhwp/pull/10446) | 승인 | 동해 보고서 이월 그림 |
| [#10448](https://github.com/edwardkim/rhwp/pull/10448) | 승인 | 작은 글꼴 표 높이 저장 |
| [#10449](https://github.com/edwardkim/rhwp/pull/10449) | 승인 | 중첩 누름틀 조회·수정·삭제 |
| [#10450](https://github.com/edwardkim/rhwp/pull/10450) | 승인 | 자리차지 표의 행·열 크기 지정 |
| [#10451](https://github.com/edwardkim/rhwp/pull/10451) | 승인 | 081226 116쪽 보고서 그림 및 개요 |
| [#10452](https://github.com/edwardkim/rhwp/pull/10452) | 메인터너 보정 후 수용 가능 | 동해 131쪽 그림 배치, #10451와 삽입 위치 충돌 해결 |
| [#10453](https://github.com/edwardkim/rhwp/pull/10453) | 승인 | UTF-16 원문 보존, 낡은 표 높이, 자리차지 표 뒤 글자처럼 표 |

## 검토 증적

- [Native 전쪽 비교](evidence-native.json) · [WASM 전쪽 비교](evidence-wasm.json) 및 [추가 131쪽·6개 문서 Native](new-evidence-native.json) · [WASM](new-evidence-wasm.json). 실제 인쇄본은 각각 PDF의 Creator·Producer를 확인한 데스크톱 한컴 2020 또는 2024 Hancom PDF Print입니다.
- 두 출력 경로에서 638개 문서-페이지-출력 행을 대조했습니다. 같은 조건 기준판 대비 하락은 없었습니다. 636행이 98% 이상입니다. 동해 보고서 63쪽은 HWP JPEG와 PDF 내 이미지의 재압축 차이 때문에 Native 97.85%, WASM 97.83%로, 제공 원 PR과 같은 조건 재측정에서도 동일합니다. [이미지 근거](10452/p63-image-provenance.json)
- 제출자가 산출한 TSV의 낮은 행은 삭제하지 않았습니다. `#10443`, `#10446`, `#10451`, `#10452`의 원 head를 독립 빌드한 뒤 같은 입력·공급 글꼴·환경에서 비교했습니다. 동일한 조건의 출력은 모든 해당 쪽에서 일치했습니다. [원 head·통합 출력 동일성](source-identity.json)
- 상주 서식과 규제영향분석서는 PDF에서 확인한 정확한 프로그램을 공급했습니다. [Type 3 기호 및 TTF 인쇄 프로그램 근거](10453/print-font-evidence/README.md)
- [최종 전체 테스트](validation.json) · [Native Skia 검사 내역](native-skia-results.json) · [빌드 영수증](final-tools-receipt.json) · [실제 브라우저 기준](actual-wasm-base.json) · [후보](actual-wasm-final.json) · [Direct PDF](direct-public-final.json).
- [Linux GL 소프트웨어 장치 계약](10444/gl-contracts.json) 및 [Vulkan 소프트웨어 장치 probe](10444/vulkan-probe.json). 실제 Metal·D3D12·Vulkan 하드웨어 성능은 이 증적의 범위에 포함하지 않았습니다. Windows D3D12 빌드 및 fence 계약, Linux Flutter owner·texture 계약은 별도 확인했습니다.
- [보호문서 전쪽 비교](protected-validation.json). Native·WASM 48개 데이터셋, 5,264행에서 하락·누락 각각 0행, 상승 12행입니다. 중첩 표 5·8·9쪽과 농업직업교육 보고서 84·312·577쪽의 두 경로 하한을 상향했습니다. [초기 통합판 대비 최종 보호문서](protected-initial-to-final.json) 5,264행에서도 하락 0행입니다.

완료 이슈는 #10404, #10447, #10343, #10247, #10284입니다. #10348은 기존 종료 상태를 확인하고, #1095·#10367·#8483의 범위가 더 넓어 해당 이슈는 추적을 유지합니다.

[최초 CI 보호 기준 해시 오류와 누락 참조 동기화 근거](protected-hash-sync.md) · Visual Sweep Python 검사 288건 통과.
