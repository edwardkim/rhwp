//! CLI가 외부에 공개하는 결정론적 메타데이터 표면.

pub(crate) mod capabilities;
pub(crate) mod help;
pub(crate) mod mcp;

// CLI recordFields와 MCP outputFields가 함께 쓰는 문서별 벤치 결과의 최상위 필드.
const BENCH_FIELDS: &[&str] = &[
    "schemaVersion",
    "metric",
    "unit",
    "iterations",
    "warmups",
    "nativeSkia",
    "note",
    "samples",
];
