# #10656 / #10639 메인터너 검토 — 나눔명조 실제 공급과 한점 리더

원 PR의 한컴 2020 Print와 2024 대조는 본문 나눔명조 미설치로 Haansoft Batang을 사용했다. MCP 서버에 Ubuntu의 공식 배포 나눔명조 Regular, Bold, ExtraBold를 설치했고 win10-ted에도 같은 SHA-256으로 등록했다. 동일 원본을 다시 한컴 2020 Hancom PDF로 인쇄한 결과 27쪽이 유지되고 NanumMyeongjo 및 NanumMyeongjoBold가 실제 임베드됐다. 새 PDF SHA-256 `d6dad843ffa5c29de3fb185beb91745e0bbd443759ffd79c19c0edebc83570ea`, Creator Hwp 2020 11.0.0.9172, Producer Hancom PDF 1.3.0.550.

현재 통합 체리픽 코드의 새 기준 Native 전 27쪽 최저 96.42%, 4쪽 97.78%, 7쪽 96.42%. 같은 공급에서 고정한 devel은 6쪽 23.39%, 16쪽 28.22%로 원 PR의 조판 수정 대상 결함이 확인된다. 4·7쪽의 남은 차이는 U+2024 `․`에서 시작한다.

원 프로그램 NanumMyeongjo.ttf SHA-256 `a21faae83d2d16d11c639f04f25fbe410eda905969ad75eff50d63ca31569f25`의 cmap에는 U+2024가 없다. 한컴 PDF는 이 글자만 Haansoft Batang으로 공급하고 HBATANG.TTF의 hmtx는 178/1024em이다. 4쪽 `직․성명`에서 PDF의 점 전진은 약 2.8px(16px 글자), 후보는 16.0px다. 7쪽 `노후․불`의 20px 글자에서 PDF는 약 3.5px, 후보는 19.5px다. 같은 원본의 점 주변 글자 원점은 이 폭 차이를 누적하여 어긋난다. 7쪽 표의 선과 다른 문단은 직접 대조했고 배치 선은 유지된다.

따라서 실제 원 프로그램 결측과 독립 Print의 공급자를 근거로 나눔명조 Regular의 U+2024 하나를 기존 확인된 결측 공급자 처리에 추가한다. HFT 원본 및 다른 문자·굵기에서 측정되지 않은 대체나 벡터 점을 도입하지 않으며, Native/WASM 전쪽 재검증과 기존 보호 검사로 효과를 확인한다.

Native 보정 후 27쪽 모두 98% 이상이며 최저 98.84%다. 새 독립 PDF와 동일 공급 조건에서 전쪽 재검증했다. 최종 WASM 및 관계형 검증은 후속 단계에서 실행한다.
