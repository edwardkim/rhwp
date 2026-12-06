# 공백 최소폭 회귀의 생성 원본과 한컴 저장본

[검사](../../tests/cases/issue_7418_condense_new_word_needs_natural_fit.rs)는 이 폴더의 생성 HWPX 11개를 재조판해 `*-hancom-2024.hwpx`의 저장 줄과 대조한다. [생성기](../../mydocs/tech/investigations/issue-7418/probes)는 글머리표, 칸 문단, 문단 끝 공백, 자간 등을 바꿔 줄바꿈 경계를 만든다. 생성본의 저장 줄은 구역 정의가 있는 빈 첫 문단에 한 개 있다. 비교 대상 본문에는 저장 줄이 없다.

| 인쇄 대상 | 출력 | 출처 |
| --- | --- | --- |
| 원래 한컴 세션에서 본 문서 | `pdf/issue7418/<stem>-2024.pdf` | [원 PR #7476](https://github.com/edwardkim/rhwp/pull/7476) 및 [통합 PR #7568](https://github.com/edwardkim/rhwp/pull/7568). PDF Creator는 한컴 2024 13.0.0.564, Producer는 Hancom PDF 1.3.0.547이다. |
| 생성 HWPX를 열어 인쇄 | `pdf/issue7418/<stem>-hwpx-2024.pdf` | [11개 생성본의 Print 영수증](../../mydocs/pr/assets/issue9610/receipts.json). 입력·PDF SHA-256, job, 상태·다운로드 결과를 대조했다. |
| 한컴에서 저장한 HWPX를 다시 열어 인쇄 | `pdf/issue7418/<stem>-hancom-2024-hwpx-2024.pdf` | [#9603의 저장본 영수증](https://github.com/edwardkim/rhwp/blob/7ff662279a5583a66317d49e96404853d97449ef/mydocs/pr/assets/issue9602/receipts.json). 같은 문서의 저장본은 생성본과 파일 해시가 다르다. |

생성본과 저장본을 다시 연 두 인쇄는 같은 Windows 한컴 2024 13.0.0.4225, Hancom PDF 1.3.0.550, `hancom2024_pdf_driver_one_up`, method 0, `input_preprocess: none` 조건이다. 과거 PDF의 정확한 요청 입력과 job을 이 두 새 영수증으로 소급해 판정할 수 없다.

## 쪽별 대조

11개 생성본에서 총 50쪽을 인쇄했다. [쪽별 비교 원장](../../mydocs/pr/assets/issue9610/comparison.json)은 생성본 인쇄물과 대조한 두 PDF의 SHA-256, 쪽수, 쪽별 RGB 해시·차이 픽셀 수와 텍스트 일치 여부를 담는다. pypdfium2 5.13.0에서 96 DPI로 확인했다.

| 생성본 Print의 대조 대상 | 쪽수·용지·추출 텍스트 일치 | RGB 일치 | 차이가 관측된 쪽 |
| --- | ---: | ---: | --- |
| 같은 빌드에서 다시 연 한컴 저장본 | 50/50 | 50/50 | 0 |
| 원 PR의 같은 세션 PDF | 50/50 | 45/50 | `condense_bullet_synthetic` 1쪽 244픽셀. `list_marker_head_synthetic` 1~4쪽 각각 770·780·898·122픽셀. |

이 입력에서는 현행 드라이버로 인쇄할 때 생성본을 재조판한 결과와 저장본을 다시 연 결과가 동일했다. 과거 출력과 관측한 다섯 쪽의 차이에서 제품·드라이버·글꼴 환경 각각의 영향은 확인되지 않았다.

## 재현

저장소 루트에서 원본·PDF 바이트와 인쇄 기록을 대조한다.

```sh
python3 tools/oracle_public/audit_print_pairs.py --repo-root . \
  --receipts mydocs/pr/assets/issue9610/receipts.json --output output/issue9610-audit.json
```

아래 명령은 원장의 모든 쪽을 PDF에서 다시 읽어 용지·텍스트·RGB 해시·차이 픽셀 수를 검사한다. `upstream`은 `edwardkim/rhwp` 원격이다. 저장본 PDF는 #9603의 고정 커밋에서 읽는다.

```sh
git fetch upstream refs/pull/9603/head
python3 - <<'PY'
import hashlib
import json
from pathlib import Path
import subprocess
import numpy as np
import pypdfium2 as pdfium

def digest(data):
    return hashlib.sha256(data).hexdigest()

ledger = json.loads(Path("mydocs/pr/assets/issue9610/comparison.json").read_bytes())
for case in ledger["cases"]:
    actual = Path(case["pdf"]).read_bytes()
    assert digest(actual) == case["pdf_sha256"]
    for group in ("original_session", "reopened_saved"):
        ref = case[group]
        if group == "original_session":
            data = Path(ref["pdf"]).read_bytes()
        else:
            target = ledger["saved_source_revision"] + ":" + ref["pdf"]
            data = subprocess.check_output(["git", "show", target])
        assert digest(data) == ref["pdf_sha256"]
        with pdfium.PdfDocument(actual) as current, pdfium.PdfDocument(data) as reference:
            assert len(current) == len(reference) == len(ref["pages"])
            for row in ref["pages"]:
                i = row["page"] - 1
                a, b = current[i], reference[i]
                assert (a.get_size() == b.get_size()) == row["same_size"]
                assert (a.get_textpage().get_text_range() == b.get_textpage().get_text_range()) == row["same_text"]
                new, old = [np.asarray(page.render(scale=96/72).to_pil().convert("RGB")) for page in (a, b)]
                assert digest(new.tobytes()) == row["input_print_rgb_sha256"]
                assert digest(old.tobytes()) == row["reference_rgb_sha256"]
                assert int(np.any(new != old, axis=2).sum()) == row["different_pixels"]
    print(case["input"], case["reference_pages"])
PY
```
