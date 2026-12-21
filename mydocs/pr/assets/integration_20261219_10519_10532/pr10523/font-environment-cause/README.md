# 동일 Linux 조건 대조의 빈 반각 낫표 원인

첫 Linux 대조에서 원 #10523 head의 8·21쪽 Native가 모두 99.97%였으나 통합 후보는 각각 99.77%, 99.67%였다. 21쪽과 8쪽의 render tree 차이는 #10519에서 확정한 반각 낫표 `｢｣`(U+FF62, U+FF63)의 기호 슬롯 소유권이다. 후보의 반각 낫표는 해당 구형 글꼴의 이름으로 별도 런이 된다.

직접 비교 결과 두 낫표의 원점은 보존되지만 후보 화면에서 잉크가 사라졌다. Linux 호스트의 Fontconfig 목록에는 실제 원본 공급 목록에 없는 과거 가공 파일 `hanyang-original-complete-symbols.otf`(SHA-256 `04264432d4d3d30eb2b4d0174b4c191b0418ebc2729bdeee8978305ceb8b14d1`)가 시스템 경로에 남아 있었다. 이 파일의 FF62/FF63 cmap에는 각각 uniFF62/uniFF63이 있고 폭은 500이나 실제 윤곽 경계가 모두 없다. 한양신명조의 실제 공급본 HGSMJ-small.otf에는 두 코드포인트가 없고, 원본 Haansoft Batang(HBATANG.TTF) 및 함초롬바탕에는 실제 윤곽이 있다.

Fontconfig의 이번 실행 범위에서만 해당 가공 파일을 제외하고 원본과 후보를 같은 조건으로 재출력했다. 글꼴 파일 자체와 기존 기준 PDF, 판정 방법은 그대로다.

| 페이지 | 초기 원 head | 초기 통합 후보 | 가공 파일 제외 원 head | 가공 파일 제외 후보 |
| ---: | ---: | ---: | ---: | ---: |
| 8 | 99.97 | 99.77 | 99.97 | 99.97 |
| 21 | 99.97 | 99.67 | 99.97 | 99.97 |

- [21쪽 초기 review](contaminated/review_021.png) · [overlay](contaminated/overlay_021.png)
- [21쪽 정합 review](clean/review_021.png) · [overlay](clean/overlay_021.png)
- [8쪽 초기 review](contaminated/review_008.png) · [overlay](contaminated/overlay_008.png)
- [8쪽 정합 review](clean/review_008.png) · [overlay](clean/overlay_008.png)

기존 Linux 측정의 가공 파일 개입을 제품 조판 하락의 최종 증거로 사용하지 않는다. 원 프로그램과 기본 OS 글꼴을 공급한 별도의 동일 Linux 환경에서 전쪽 Native 대조를 완료하고, fresh WASM은 실제 사용자 Mac의 기존 최종 검증과 원 head package를 동일 조건에서 비교한다.
