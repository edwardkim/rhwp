"""보존된 PDF 종료 결과에서 원본·PDF 경로와 작업 ID를 연결한다."""

import re
from pathlib import PureWindowsPath

JOB = re.compile(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}")


def one_field(record, names):
    keys = record.keys() & names
    if len(keys) != 1:
        raise ValueError(f"하나의 필드가 필요하다: {sorted(names)}")
    return record[next(iter(keys))]


def terminal_pairs(document):
    if not isinstance(document, dict):
        raise ValueError("종료 결과 영수증은 객체여야 한다")
    collections = {"outputs", "records"}
    paths = {"input", "pdf", "input_path", "pdf_path"}
    jobs = {"job_id", "print_job_id"}
    results = {"result", "print_result"}
    if document.keys() & collections:
        if document.keys() & (paths | jobs | results):
            raise ValueError("작업 목록과 개별 작업을 함께 지정할 수 없다")
        rows = one_field(document, collections)
    else:
        rows = [document]
    if not isinstance(rows, list) or not rows:
        raise ValueError("비어 있지 않은 작업 목록이 필요하다")

    pairs = []
    seen = set()
    for row in rows:
        if not isinstance(row, dict) or row.keys() & collections:
            raise ValueError("각 행에는 하나의 인쇄 작업이 필요하다")
        locators = row.keys() & paths
        if locators == {"input", "pdf"}:
            source, pdf = row["input"], row["pdf"]
        elif locators == {"input_path", "pdf_path"}:
            source, pdf = row["input_path"], row["pdf_path"]
        else:
            raise ValueError("원본과 PDF의 경로 쌍이 없거나 모호하다")
        if any(not isinstance(p, str) or "\\" in p or PureWindowsPath(p).drive for p in (source, pdf)):
            raise ValueError("저장소 상대 경로가 필요하다")
        job = one_field(row, jobs)
        result = one_field(row, results)
        if (not isinstance(job, str) or not JOB.fullmatch(job) or job in seen
                or not isinstance(result, dict) or result.get("job_id") != job
                or result.get("status") != "success" or result.get("format") != "pdf"
                or row.get("status", "success") not in ("success", "succeeded", "downloaded")):
            raise ValueError("고유한 작업 ID와 성공한 PDF 종료 결과가 필요하다")
        seen.add(job)
        pairs.append({"input": source, "pdf": pdf, "input_sha256": row.get("input_sha256"),
                      "pdf_sha256": row.get("pdf_sha256"), "job_id": job, "print_result": result})
    return pairs
