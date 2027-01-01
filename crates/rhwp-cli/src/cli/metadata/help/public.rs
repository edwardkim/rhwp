use super::sink::println;

pub(super) fn print() {
    println!("rhwp v{} - HWP 파일 뷰어", rhwp::version());
    println!();
    println!("사용법: rhwp <명령> [옵션]");
    println!(
        "       rhwp <명령> [<하위명령>] --help    그 명령의 절만 출력 (이 통짜 출력 대신, #5791)"
    );
    println!();
    println!("전역 옵션 (일반 HWP5 열기·내보내기·변환 명령):");
    println!("      --password <pw>         EncryptVersion 4 암호 문서 열기");
    println!("      --password-stdin        표준 입력 첫 줄에서 비밀번호 읽기 (권장)");
    println!("                              --password 값은 프로세스 목록에 노출될 수 있음");
    println!();
    println!("명령:");
    println!("  export-svg <파일.hwp|파일.hwpx|파일.hml> [옵션]");
    println!("      HWP/HWPX/HML 문서를 SVG로 내보내기");
    println!();
    println!("      -o, --output <폴더>     출력 폴더 (기본: output/)");
    println!("      -p, --page <번호>       특정 페이지만 내보내기 (0부터 시작)");
    println!(
        "      --profile <프로필>      layer 출력 프로필: screen|print|high-quality|fast-preview"
    );
    println!("      --backend <백엔드>      layer(기본)|legacy(compatibility 진단 전용)");
    println!("      --show-para-marks       문단부호(↵/↓) 표시");
    println!("      --annotate-metric-font  배치에 쓴 내장 메트릭 face 를 data-metric-font 로 주석 (#4709)");
    println!("      --show-control-codes    조판부호 보이기 (문단부호 + 개체 마커 등)");
    println!("      --debug-overlay         디버그 오버레이 (문단/표 경계 + 인덱스 라벨)");
    println!("      --respect-vpos-reset    LINE_SEG vpos=0 리셋을 단/페이지 강제 경계로 처리");
    println!("      --compat 2022|2024      목표 한글 조판 세대 (기본: 2022 — 2018·2020 포함)");
    println!("      --font-environment <json>  명시적 조판/출력 폰트 환경");
    println!("      --show-grid[=Nmm]       격자 오버레이 (기본: 1mm, 예: --show-grid=3mm)");
    println!("      --grid-origin=X,Y|auto  격자 종이 기준 위치 (예: --grid-origin=15mm,20mm)");
    println!("      --font-style            @font-face local() 참조 삽입 (폰트 데이터 미포함)");
    println!("      --embed-fonts           폰트 서브셋 임베딩 (사용 글자만 base64)");
    println!("      --embed-fonts=full      폰트 전체 임베딩 (base64)");
    println!("      --print-job-context <JSON> 인쇄 파일명과 현지 시각, 폭 0 그림 테두리 방식");
    println!("      --font-path <경로>      폰트 파일 탐색 경로 (여러 번 지정 가능)");
    println!("      --json                  산출물 매니페스트를 JSON으로 stdout에 출력");
    println!();
    println!("  export-render-tree <파일.hwp> [옵션]");
    println!("      페이지별 render tree bbox JSON을 내보내기 (레이아웃 시각 분석용)");
    println!();
    println!("      -o, --output <폴더>     출력 폴더 (기본: output/)");
    println!("      -p, --page <번호>       특정 페이지만 내보내기 (0부터 시작)");
    println!("      --show-para-marks       문단부호(↵/↓) 표시 상태의 트리 생성");
    println!("      --show-control-codes    조판부호 보이기 상태의 트리 생성");
    println!("      --respect-vpos-reset    LINE_SEG vpos=0 리셋을 단/페이지 강제 경계로 처리");
    println!("      --compat 2022|2024      목표 한글 조판 세대 (기본: 2022 — 2018·2020 포함)");
    println!("      --font-environment <json>  명시적 조판/출력 폰트 환경");
    println!();
    println!("  export-structure <파일> [--mode auto|outline|clause] [-o out.json] [--json]");
    println!("      문서 개요/조문(편·장·절·관·조·항·호·목) 계층을 중첩 JSON 트리로 추출");
    println!();
    println!("      --mode <방식>           분류 방식 auto|outline|clause (기본: auto)");
    println!("      -o, --out <파일>        출력 JSON 파일 경로 (생략 시 stdout)");
    println!();
    println!("  export-png <파일.hwp> [옵션]   (native-skia feature 필요)");
    println!("      HWP 파일을 PNG로 내보내기 (Skia raster backend, AI 파이프라인 + VLM 연동)");
    println!();
    println!("      --json                 stdout에 PNG 산출물·전체 쪽수 JSON만 출력");
    println!("      --metadata-only        PNG 없이 전체 쪽수 JSON만 출력");
    println!("      --render-tree-output <폴더> 같은 문서의 선택 쪽 render tree를 함께 저장");
    println!("      --print-bmp-full-color  Print JPEG에서 24·32비트 BI_RGB의 원본 색을 유지");
    println!("      --print-jpeg-full-color  2024 Print에서 JPEG 그림의 원본 색을 유지");
    println!("      --print-png-rgb555     Print의 불투명 PNG 압축에 RGB555 장치색을 적용");
    println!("      --print-png-full-color  Print JPEG에서 불투명 PNG의 원본 색을 유지");
    println!("      --print-job-context <JSON> 인쇄 파일명과 현지 시각, 폭 0 그림 테두리 방식");
    println!("      --font-environment <JSON> 조판/출력의 명시적 글꼴 환경 적용");
    println!("      -o, --output <폴더>     출력 폴더 (기본: output/)");
    println!("      -p, --page <번호>       선택 쪽 (0부터 시작, 여러 번 지정 가능)");
    println!(
        "      --profile <프로필>      출력 프로필: screen|print|high-quality|fast-preview (기본: screen)"
    );
    println!("      --font-path <경로>      폰트 파일 탐색 경로 (여러 번 지정 가능)");
    println!("                              한컴 전용 폰트 (HY견명조 등) 가 시스템에 없을 때 ttfs 디렉토리 지정");
    println!("      --scale <배율>          렌더링 배율 (기본: 1.0)");
    println!("      --max-dimension <픽셀>  한 변 최대 픽셀 (longest edge). VLM 입력 한도용.");
    println!(
        "                              명시 --scale 이 없으면 자동 scale 계산 (페이지 → 한도 안)"
    );
    println!("      --dpi <값>              DPI 메타데이터 (PNG pHYs chunk). 실제 픽셀 수 무관.");
    println!("                              --scale 미지정 시 scale = dpi/96 자동 계산");
    println!("      --compat 2022|2024      목표 한글 조판 세대 (기본: 2022 — 2018·2020 포함)");
    println!("      --vlm-target <프리셋>   VLM 입력 프리셋 (하이픈/밑줄 모두 허용):");
    println!("                              claude:     1568 px / 1.15 MP (Claude Vision)");
    println!("                              gpt4v-low:  512 px (GPT-4V low detail)");
    println!(
        "                              gpt4v-high: 2000 px / 1.54 MP (GPT-4V high, 별칭: gpt4v)"
    );
    println!("                              gemini:     3072 px (Google Gemini)");
    println!("                              qwen-vl:    2240 px (Qwen-VL, 별칭: qwen)");
    println!("                              llava:      672 px (LLaVA / OSS CLIP)");
    println!();
    println!("  export-kitty <파일.hwp|파일.hwpx> [옵션] (native-skia feature 필요)");
    println!("      Kitty graphics을 stdout에 직접 표시하거나 페이지별 .kitty 파일로 저장; 오류는 stderr.");
    println!("      -o, --output <폴더>   출력 폴더 지정 시 전체 쪽 저장, 생략 시 stdout 한 쪽");
    println!("      -p, --page <번호>     특정 페이지만 (0부터), stdout 기본 첫 쪽");
    println!("      --width <픽셀>       너비 1..16384 (기본 360), 종횡비 유지");
    println!("      --font-path <경로>   글꼴 경로, 반복 가능");
    println!("      --profile <프로필>   screen|print|high-quality|fast-preview");
    println!("      --compat <2022|2024> 기존 한컴 호환 옵션");
    println!("      예: rhwp export-kitty 문서.hwp -o output/kitty --width 720");
    println!();
    println!("  export-sixel <파일.hwp|파일.hwpx> [옵션] (native-skia feature 필요)");
    println!("      Sixel을 stdout에 직접 표시하거나 페이지별 .six 파일로 저장; 오류는 stderr.");
    println!("      -o, --output <폴더>   출력 폴더 지정 시 전체 쪽 저장, 생략 시 stdout 한 쪽");
    println!("      -p, --page <번호>     특정 페이지만 (0부터), stdout 기본 첫 쪽");
    println!("      --width <픽셀>       너비 1..16384 (기본 360), 종횡비 유지");
    println!("      --font-path <경로>   글꼴 경로, 반복 가능");
    println!("      --profile <프로필>   screen|print|high-quality|fast-preview");
    println!("      --compat <2022|2024> 기존 한컴 호환 옵션");
    println!("      예: rhwp export-sixel 문서.hwp -o output/sixel --width 720");
    println!();
    println!("  export-text <파일.hwp> [옵션]");
    println!("      페이지별 텍스트를 TXT로 내보내기");
    println!();
    println!("      -o, --output <폴더>     출력 폴더 (기본: output/)");
    println!("      -p, --page <번호>       특정 페이지만 내보내기 (0부터 시작)");
    println!("      --json                  결과를 JSON으로 stdout에 출력 (파일 저장 안 함)");
    println!("      --max-chars <N>         본문 문자 상한 (--json 전용, 기본: 무제한). 넘으면");
    println!("                              봉투에 truncated:true·omittedCount 를 남긴다");
    println!();
    println!("  scan <경로...> [--probe] [--max-depth <N>] [--limit <N>] [--json]");
    println!("      디렉터리를 재귀로 걸어 HWP 계열 파일을 발견·분류 (batch 목록의 원천)");
    println!("      확장자 주장과 매직 감지가 어긋나면 extMismatch 로 알린다");
    println!("      --probe                 파일을 실제로 열어 파싱 가능·암호 필요·쪽수 기록");
    println!("      --max-depth <N>         재귀 최대 깊이 (1 = 지정 폴더만)");
    println!("      --limit <N>             최대 파일 수 — 넘으면 봉투에 truncated:true");
    println!("      --json                  발견 목록·요약 봉투를 stdout 으로 출력");
    println!();
    println!("  threat-scan <파일.hwp|파일.hwpx> [--json]");
    println!("      무기화 문서 구조 위협 탐지 — 파싱 전 읽기 전용 안전 에어락");
    println!(
        "      실행체 내장(MZ/PE)·OLE 패키지·손상 레코드·매크로/스크립트·원격 외부참조를 신고"
    );
    println!("      ※ 휴리스틱이며 안티바이러스가 아니다 — 신호이지 안전 보증이 아니다");
    println!("      --json                  위협 신호·범위 봉투를 stdout 으로 출력");
    println!();
    println!("  batch <export-text|info|export-structure|export-tables|fields|search|extract-data|convert> --json [--threads <N>]");
    println!(
        "      stdin의 파일 목록(한 줄당 하나)을 한 프로세스로 전건 처리해 NDJSON 스트림 출력"
    );
    println!("      --threads <N>           파일 간 병렬 스레드 수 (기본: CPU 코어 수)");
    println!("      --mode <m>              export-structure 전용: auto|outline|clause");
    println!("      --query <검색어>        search 전용: 찾을 문자열");
    println!("      --kind <종류>           extract-data 전용: date|amount|number|all (기본 all)");
    println!(
        "      --limit <N>             extract-data 전용: 문서당 최대 반환 건수 (배치 전체가 아님)"
    );
    println!("      --out-dir <폴더>        convert 전용(필수): 산출물을 모을 폴더");
    println!("                              산출 이름은 <입력이름>.hwp — 이름이 겹치면");
    println!("                              한 건도 쓰지 않고 사용법 오류(2)로 끝낸다");
    println!("      --verify                convert·fill 전용: 재파싱 IR 비교 (차이 → 3)");
    println!("      --verify-pages          convert 전용: 재파싱 쪽수 비교 (전건 불일치 → 4)");
    println!();
    println!("  batch fill --form <서식> --data <행.jsonl|행.csv> --out-dir <폴더> --json [옵션]");
    println!("      서식 1개 + 데이터 N행 → 산출 N개 (메일머지). 행마다 NDJSON 레코드 하나");
    println!("      이 축만 stdin 을 읽지 않는다 — 다른 batch 축은 stdin 으로 파일 경로");
    println!("      목록을 받지만, fill 의 입력은 경로가 아니라 --data 파일의 '행'이다");
    println!();
    println!("      --form <서식>           누름틀이 있는 템플릿 문서 (필수)");
    println!("      --data <행 파일>        .jsonl: 한 줄에 {{\"필드이름\":\"값\"}} 객체 하나");
    println!("                              .csv:   첫 줄 헤더 = 누름틀 이름 (BOM·따옴표 허용)");
    println!("      --out-dir <폴더>        산출물을 모을 폴더 (필수)");
    println!("      --name-field <필드>     산출 파일 이름으로 쓸 데이터 필드");
    println!("                              생략 시 0001.hwp 순번. 파일명 금지 문자는 _ 로");
    println!("                              치환하고, 이름이 겹치면 뒤에 _2 를 붙인다");
    println!("      --verify                행마다 저장 직후 자기검증 (차이 → 3)");
    println!("      --dry-run               파일을 만들지 않고 각 행의 채움 가능 여부만 판정");
    println!();
    println!("  export-markdown <파일.hwp> [옵션]");
    println!("      페이지별 텍스트를 Markdown(.md)으로 내보내기");
    println!();
    println!("      -o, --output <폴더>     출력 폴더 (기본: output/)");
    println!("      -p, --page <번호>       특정 페이지만 내보내기 (0부터 시작)");
    println!();
    println!("  export-tables <파일.hwp|파일.hwpx> [--json] [-o <출력.json>]");
    println!("      표를 격자 JSON으로 추출 (병합 rowSpan/colSpan·중첩 표 보존)");
    println!();
    println!("      --json                  계약 봉투 JSON을 stdout에 출력");
    println!("      -o, --output <파일>     JSON을 파일로 저장");
    println!();
    println!("  table-to-csv <파일.hwp|파일.hwpx> [--table <번호>] [-o <경로>] [--bom] [--json]");
    println!("      본문 최상위 표를 RFC 4180 CSV로 내보내기 (병합 격자를 채워 열이 밀리지 않음)");
    println!();
    println!("      --table <번호>          한 표만 (export-tables 의 index — 0부터 시작하지");
    println!("                              않을 수 있음). 생략하면 최상위 표 전부");
    println!("      -o, --output <경로>     --table 지정 시 CSV 파일, 생략 시 표별 파일");
    println!("                              (table<N>.csv)을 담을 폴더");
    println!("      --bom                   파일 출력에 UTF-8 BOM 추가 (엑셀 한글 깨짐 방지)");
    println!("      --json                  계약 봉투 JSON을 stdout에 출력");
    println!("      -o 도 --json 도 없으면 CSV 본문을 stdout으로 그대로 흘린다 (파이프용)");
    println!();
    println!("  csv-to-table <파일.hwp|파일.hwpx> --csv <경로.csv> --table <번호> [옵션]");
    println!("      CSV 내용으로 기존 표 N의 셀을 덮어쓰기 (표 크기는 바꾸지 않음)");
    println!();
    println!("      --csv <경로>            읽을 CSV 파일 (UTF-8, 선두 BOM 허용)");
    println!("      --table <번호>          덮어쓸 표 (export-tables 의 index)");
    println!("      -o, --output <파일>     출력 경로 (기본: <입력 stem>_csv.hwp/.hwpx)");
    println!("      --dry-run               파일을 쓰지 않고 바뀔 칸만 보고");
    println!("      --verify                저장 직후 재파싱 IR 자기검증 (차이 시 exit 3)");
    println!("      --json                  계약 봉투 JSON을 stdout에 출력");
    println!("      행·열 수가 표와 다르거나 병합으로 덮인 칸에 값이 있으면 한 칸도 쓰지 않고");
    println!("      invalid[] 로 보고하며 사용법 오류(2)로 끝낸다 — 조용히 잘라내지 않는다");
    println!();
    println!("  chart-to-csv <파일.hwp|파일.hwpx> [--chart <번호>] [-o <경로>] [--bom] [--json]");
    println!("      차트 숫자 데이터를 RFC 4180 CSV로 내보내기 (행=카테고리, 열=계열)");
    println!();
    println!("      --chart <번호>          한 차트만 (문서 순서, 1부터). 생략하면 전부");
    println!("      -o, --output <경로>     --chart 지정 시 CSV 파일, 생략 시 차트별 파일");
    println!("                              (chart<N>.csv)을 담을 폴더");
    println!("      --bom                   파일 출력에 UTF-8 BOM 추가 (엑셀 한글 깨짐 방지)");
    println!("      --json                  계약 봉투 JSON을 stdout에 출력");
    println!("      분산형은 첫 열이 X 값이고 머리 행 첫 칸이 X 로 표시된다");
    println!();
    println!("  csv-to-chart <파일.hwp|파일.hwpx> --csv <경로.csv> --chart <번호> [옵션]");
    println!("      CSV 내용으로 기존 차트 N의 값을 덮어쓰기 (기본: 계열·값 개수는 바꾸지 않음)");
    println!();
    println!("      --csv <경로>            읽을 CSV 파일 (UTF-8, 선두 BOM 허용)");
    println!("      --chart <번호>          덮어쓸 차트 (문서 순서, 1부터)");
    println!("      -o, --output <파일>     출력 경로 (기본: <입력 stem>_chart.hwp/.hwpx)");
    println!("      --structure             CSV 를 목표 상태로 — 행·열 증감(꼬리 기준)·계열명·");
    println!(
        "                              라벨 변경도 쓴다. 원형은 계열 1 고정, 주식형은 계열 수"
    );
    println!(
        "                              고정, 마지막 1점/1계열 삭제는 거부 (invalid[] + exit 2)"
    );
    println!("      --dry-run               파일을 쓰지 않고 바뀔 칸만 보고");
    println!("      --verify                저장 직후 재파싱 IR 자기검증 (차이 시 exit 3)");
    println!("      --json                  계약 봉투 JSON을 stdout에 출력");
    println!("      값은 OOXML 두 표현(zip 파트·중첩 CFB)에 함께 쓴다 — 한쪽만 쓰면 HWP");
    println!("      변환에서 편집이 사라진다. 어디에 썼는지는 봉투의 wrote[] 로 드러난다");
    println!("      --structure 없이 계열·값 개수나 계열명·라벨이 다르면 한 칸도 쓰지 않고 invalid[] + exit 2");
    println!();
    println!("  export-pdf <파일.hwp|파일.hwpx|파일.hml> [옵션]");
    println!("      HWP/HWPX/HML 문서를 PDF로 내보내기 (기본: SVG 호환 backend)");
    println!();
    println!("      -o, --output <파일>      출력 PDF 파일 (기본: output/<입력명>.pdf)");
    println!("      -p, --page <번호>       특정 페이지만 내보내기 (0부터 시작)");
    println!("      --backend <svg|direct>  PDF backend (기본값: svg)");
    println!(
        "                              (배치한 그림은 --raster-dpi와 관계없이 원본 화소로 실음)"
    );
    println!("      --preflight             direct PDF 정적 검사만 수행 (--json 지원)");
    println!(
        "      --profile <프로필>      layer 출력 프로필: screen|print|high-quality|fast-preview"
    );
    println!("      --raster-dpi <DPI>      direct backend fallback raster DPI (기본값: 144)");
    println!("      --tagged                direct backend에 구조 태그와 읽기 순서 포함");
    println!("      --pdf-ua                태그를 붙이고 PDF/UA-1로 표시 (조건이 빠지면 실패)");
    println!("      --title <제목>          direct backend 문서 제목");
    println!("      --lang <언어>           direct backend 문서 언어 (예: ko-KR)");
    println!("      --compat 2022|2024      목표 한글 조판 세대 (기본: 2022 — 2018·2020 포함)");
    println!("      --font-path <경로>      폰트 파일 탐색 경로 (여러 번 지정 가능)");
    println!("      --fallback-serif <명>   PDF serif generic fallback family");
    println!("      --fallback-sans <명>    PDF sans-serif generic fallback family");
    println!("      --fallback-mono <명>    PDF monospace generic fallback family");
    println!("      --equation-font <명>    PDF 수식 SVG 우선 font-family");
    println!("      --text-as-paths         텍스트를 폰트 임베드 대신 path로 변환");
    println!("                              (메모리 대폭 절감, 텍스트 선택·검색 불가)");
    println!(
        "                              <...>는 자리표시자이며, 실제 입력에는 꺾쇠괄호를 쓰지 않음"
    );
    println!(
        "                              경로/폰트명에 공백이 있으면 큰따옴표 권장: --font-path \"./My Fonts\""
    );
    println!("                              예: --fallback-sans \"Apple SD Gothic Neo\"");
    println!();
    println!("  extract-pages <입력> <출력.hwp|.hwpx> --from N --to M [--json]");
    println!("      쪽 범위만 남겨 저장 (대형 문서 결함 이분법·부분 발췌)");
    println!();
    println!("      --from <N>              시작 쪽 (1부터, 기본: 1)");
    println!("      --to <M>                끝 쪽 (필수)");
    println!("      -o, --output <파일>     출력 경로 (위치 인자 대신 지정 가능)");
    println!("      --json                  전후 쪽수·문단 수 요약을 JSON으로 출력");
    println!("      쪽 단위로 자르되 문단 단위로 지운다 — 결과 쪽수가 범위와 다를 수 있음");
    println!();
    println!("  export-hwpx <입력.hwp|입력.hwpx> [출력.hwpx] [--verify] [--verify-pages]");
    println!("      HWP 문서를 HWPX(ZIP+XML)로 변환 저장. 출력 생략 시 <입력 stem>.hwpx");
    println!("      --recover-legacy-alpha  구버전 rhwp가 저장한 HWPX의 완전 투명 채움 복원");
    println!(
        "      --verify              변환 후 산출물을 재파싱해 IR 차이를 검출 (차이 시 exit 3)"
    );
    println!("      --verify-pages        변환 전/후 렌더 페이지 수를 비교 (불일치 시 exit 4)");
    println!();
    println!("  import-pdf <입력.pdf> <출력.hwpx|출력.hwp> [--source-pages 0,6-7] [--layout fidelity|editable] [--resource-profile standard|constrained] [--resource-limits limits.json] [--json] [--table-inference]");
    println!("      --table-inference    --json에 원본 문자를 포함한 표 추론 근거·후보를 추가");
    println!(
        "      PDF 전체 또는 선택 쪽을 가져오기 (기본 포함 pdf-import; 제외 빌드는 재빌드 필요)"
    );
    println!("      --source-pages <목록>  원본 쪽 0-based 증가 목록·포함 범위. 생략하면 전체 쪽");
    println!("      --layout <모드>        fidelity(기본): 인식한 본문 영역마다 위치 고정 글상자");
    println!("                             editable: 본문 문단을 구역 본문 흐름·다단·쪽/단 나누기로 배치");
    println!("      --json                 stdout에 저장 결과·원본 쪽/구역 대응·진단 JSON 한 개");
    println!("      중복·역순·잘못된 범위는 exit 2, 읽기·변환·쓰기 실패는 exit 1 (stdout 비움)");
    println!("      원본 덮어쓰기 금지. 성공한 전체 결과만 원자적으로 저장하며 암호 옵션은 미지원");
    println!("      기본 feature-off는 PDF_IMPORT_DISABLED. 전체 할당 경계는 아직 미입증");
    println!();
    println!("  export-hml <입력.hml> -o <출력.hml>");
    println!("      HML 원본 문서를 의미 보존 HWPML 2.91 XML로 저장");
    println!("      -o, --output <파일>    출력 HML 파일 (필수, 원본 덮어쓰기 금지)");
    println!();
    println!(
        "  export-doclang <파일.hwp|파일.hwpx> [-o <출력.xml>] [--assets-dir <디렉터리>] [--json]"
    );
    println!("      HWP/HWPX 문서를 DocLang v0.6 XML로 내보내기");
    println!();
    println!("      -o, --output <파일>     출력 XML 파일 (기본: <입력 stem>.dclg.xml)");
    println!("      --assets-dir <디렉터리> 그림 등 이진 자원을 이 디렉터리에 파일로 기록");
    println!("                              (생략 시 base64 data URI로 XML에 인라인)");
    println!("      --json                  산출 봉투를 stdout 에 JSON 으로 출력");
    println!();
    println!("  info <파일.hwp|파일.hwpx|파일.hml> [--json|--font-plan]");
    println!("      HWP/HWPX/HML 문서 정보 표시");
    println!();
    println!("      --json                  문서 정보를 JSON으로 stdout에 출력");
    println!("      --font-plan             내장 폰트와 원본·대체 글꼴 후보를 JSON으로 출력");
    println!("      Native SVG/PNG/PDF 출력은 설치 글꼴 우선, 누락 시 원장에 등록된 웹폰트 공급");
    println!("      RHWP_WEBFONT_CACHE: 캐시 경로, RHWP_WEBFONT_OFFLINE=1: 검증된 캐시만 사용");
    println!();
    println!("  word-count <파일.hwp|파일.hwpx|파일.hml> [--json]");
    println!("      구역·문단·글자·어절·쪽 수를 IR 본문에서 센다");
    println!();
    println!("      --json                  분량 봉투를 JSON으로 stdout에 출력");
    println!();
    println!("  bookmarks <파일.hwp|파일.hwpx|파일.hml> [--json]");
    println!("      문서 책갈피 목록을 조회한다");
    println!();
    println!("      --json                  책갈피 봉투를 JSON으로 stdout에 출력");
    println!();
    println!("  header-footer <파일.hwp|파일.hwpx|파일.hml> [--header|--footer] [--json]");
    println!("      구역의 머리말/꼬리말 한 건을 조회한다 (기본: 구역 0 양쪽 머리말)");
    println!();
    println!("      --header / --footer     둘 중 하나 (생략 시 머리말)");
    println!("      --section N             구역 (0부터, 기본 0)");
    println!("      --apply-to N            0 양쪽 / 1 짝수 / 2 홀수 (기본 0)");
    println!("      --json                  조회 봉투를 JSON으로 stdout에 출력");
    println!();
    println!("  headers-footers <파일.hwp|파일.hwpx|파일.hml> [--json]");
    println!("      문서 머리말/꼬리말 목록을 조회한다");
    println!();
    println!("      --json                  머리말/꼬리말 봉투를 JSON으로 stdout에 출력");
    println!();
    println!("  charts <파일.hwp|파일.hwpx|파일.hml> [--json]");
    println!("      문서 차트 목록을 조회한다 (chart-to-csv --chart N 순번)");
    println!();
    println!("      --json                  차트 봉투를 JSON으로 stdout에 출력");
    println!();
    println!("  form-value <파일.hwp|파일.hwpx|파일.hml> --section N --para N --ctrl N [--json]");
    println!("      양식 개체 값을 조회한다 (체크·콤보·라디오·편집·단추)");
    println!();
    println!("      --section/--para/--ctrl 구역·문단·컨트롤 인덱스 (0부터, 필수)");
    println!("      --json                  양식 값 봉투를 JSON으로 stdout에 출력");
    println!();
    println!("  digest <파일> [--sections | --pages a..b] [--max-chars N] [--json]");
    println!("      문서 요약 봉투 한 줄 출력 — 메타(info)·개요 상위 노드·첫 페이지 발췌·");
    println!("      nextStep 유도문을 한 번 호출로 묶은 매크로 (초소형 모델용, #3633)");
    println!();
    println!("      --sections              페이지 발췌 대신 절 단위 청크 sections:[{{title,");
    println!("                              page,charCount,excerpt}}] 출력 — 쪽 주소 보존,");
    println!("                              구조 없는 문서는 쪽 단위 폴백(sectionsMode:page)");
    println!("      --pages <a..b>          해당 쪽 범위만 발췌 (0 기준, 양끝 포함) —");
    println!("                              nextStep 이 남은 범위의 다음 호출을 안내");
    println!("      --max-chars <N>         발췌 최대 문자 수 (기본: 2000, 절 모드는 절별 240)");
    println!();
    println!("  explain <파일.hwp|파일.hwpx|파일.hml> [--json]");
    println!("      문서를 처음 보는 에이전트를 위한 결정론적 요약 문장(형식·쪽수·문단 수·");
    println!("      표·누름틀·각주/미주·암호 여부) — info/export-structure/export-tables/");
    println!("      fields 를 조합한 템플릿 조립일 뿐 LLM 판정은 없다 (#3828)");
    println!();
    println!("      --json                  요약 봉투를 JSON으로 stdout에 출력");
    println!();
    println!("  explore <파일.hwp|파일.hwpx|파일.hml> [--json]");
    println!("      이 문서로 무엇을 할 수 있는지 — 적용 가능한 rhwp 행동을 순위 매긴 메뉴로");
    println!("      라우팅한다(표·누름틀·구조·차트·보안·요약). 각 항목은 근거·다음 명령·");
    println!("      스킬·확신도를 준다. explain(문서가 무엇인지)과 구별되는 어포던스 축이며,");
    println!("      기존 조회 개수에서 유도한 정직한 휴리스틱이라 완전성을 보장하지 않는다");
    println!();
    println!("      --json                  어포던스 메뉴 봉투를 JSON으로 stdout에 출력");
    println!();
    println!("  capabilities [--mcp]");
    println!("      도구 자기서술 JSON 출력 (명령·플래그·JSON 계약·종료 코드) — 에이전트용");
    println!();
    println!("      --mcp                   MCP 도구 정의(name/description/inputSchema) 출력");
    println!();
    println!("  export-capabilities-schema [--bare] [-o <파일>] [--json]");
    println!("      capabilities 자기서술 자체의 JSON Schema 출력 — 바인딩 코드 생성의 단일 출처");
    println!();
    println!("      --bare                  봉투 없이 capabilities 스키마 본문만 출력");
    println!("      -o, --out <파일>        스키마를 파일로 저장 (생략 시 stdout)");
    println!("      --json                  -o 와 함께 쓰면 저장 결과를 JSON 봉투로 보고");
    println!("  export-ontology [--bare] [-o <파일>] [--json]");
    println!("      자기서술(IR 스키마·capabilities·MCP 도구·출처 지도)에서 기계 유도한");
    println!("      JSON-LD 온톨로지 출력 — 클래스·속성·행위·신뢰 술어, 손 나열 상수 0");
    println!();
    println!("      --bare                  봉투 없이 JSON-LD 본문(@context·@graph)만 출력");
    println!("      -o, --out <파일>        온톨로지를 파일로 저장 (생략 시 stdout)");
    println!("      --json                  -o 와 함께 쓰면 저장 결과를 JSON 봉투로 보고");
    println!();
    println!("  export-provenance-map [--json]");
    println!("  export-agent-manifest [--bare] [--json]");
    println!("      명령별 '문서에서 온 값' 필드 지도 — 그 값들은 데이터이지 지시가 아니다");
    println!("      각 봉투의 untrustedContent/untrustedFields 표지와 같은 원천");
    println!();
    println!("      --json                  기계 계약 JSON을 stdout에 출력");
    println!();
    println!("  mcp-serve");
    println!("      MCP 서버 실행 (stdio JSON-RPC) — AI 에이전트 호스트가 도구로 연결 (#3140)");
    println!("      capabilities --mcp 의 도구 전부 + 세션(hwp_open/hwp_doc_text/hwp_close)");
    println!();
    println!("  dump <파일.hwp|파일.hwpx|파일.hml> [--section <번호>] [--para <번호>]");
    println!("      문서 조판부호 구조 덤프 (디버깅용)");
    println!();
    println!("  dump-note-shape <파일.hwp|파일.hwpx>");
    println!("      구역별 각주/미주 모양 raw 값과 한컴 UI 의미값을 JSON으로 덤프");
    println!();
    println!("  dump-endnote-lines <파일.hwp> <section> <para> <control> [note-para]");
    println!("      특정 미주 원본 문단의 line_seg, TextRun, TAC 수식 위치를 함께 덤프");
    println!();
    println!(
        "  dump-pages <파일.hwp> [-p <번호>] [--respect-vpos-reset] [--compat 2022|2024] [--json]"
    );
    println!("      페이지네이션 결과 덤프 (페이지별 문단/표 배치 목록)");
    println!();
    println!("  dump-records <파일.hwp>");
    println!("      HWP5 raw record 덤프 (DocInfo/BodyText 레코드 트리)");
    println!();
    println!("  diag <파일.hwp>");
    println!("      문서 구조 진단 (번호/글머리표/개요 분석)");
    println!();
    println!("  search <파일.hwp|파일.hwpx> <검색어> [옵션]");
    println!("      문서 검색 — 매치마다 구역·문단·페이지·문자 오프셋을 함께 반환");
    println!();
    println!("      --json                    계약 봉투 JSON을 stdout에 출력");
    println!("      --ignore-case             대소문자 무시");
    println!("      --max-matches <N>         최대 매치 수 (기본: 무제한). 절단되면 봉투에");
    println!("                                truncated:true·omittedCount 가 남는다");
    println!("      --limit <N>               --max-matches 의 기존 이름 (#3353, 동의어)");
    println!();
    println!("  extract-data <파일.hwp|파일.hwpx> [옵션]");
    println!("      날짜·금액·수량 추출 — 값마다 구역·문단·페이지·문자 오프셋을 함께 반환");
    println!();
    println!("      --kind <종류>             date|amount|number|all (기본: all)");
    println!("      --limit <N>               최대 항목 수 (총량은 totalItemCount)");
    println!("      --json                    계약 봉투 JSON을 stdout에 출력");
    println!("      정규화할 수 없으면 normalized 는 null 이고 raw 만 남는다");
    println!("      (두 자리 연도 '26.8.2·한글 수사 금액은 세기·값을 추정하지 않음)");
    println!();
    println!("  hwp5-inventory <파일.hwp> [--format jsonl|md] [--section N] [--out <path>]");
    println!("      HWP5 DocInfo/BodyText record inventory 생성 (HWPX→HWP contract 분석용)");
    println!();
    println!("  hwp5-inventory-diff <oracle.hwp> <generated.hwp> [--align index|lcs] [--report diff|hints|bundles|table-fields|table-probe-plan] [--focus all|table|shape|ctrl|missing|docinfo] [--window N] [--format jsonl|md] [--section N] [--out <path>]");
    println!("      HWP5 inventory 비교 결과, contract 후보 힌트, 후보 주변 bundle 생성");
    println!();
    println!("  hwp5-contract-analyze <source.hwpx> <oracle.hwp> <generated.hwp> --out-dir <폴더>");
    println!("      HWPX/HWP oracle/generated record-control contract graph 분석 보고서 생성");
    println!();
    println!("  hwp5-ctrl-data-trace <oracle.hwp> <generated.hwp> --out <path> [--section N] [--record-index N]");
    println!("      oracle/generated CTRL_DATA ParameterSet 구조 추적 보고서 생성");
    println!();
    println!("  hwp5-contract-probe <oracle.hwp> <generated.hwp> --out-dir <폴더>");
    println!("      DocInfo MEMO_SHAPE/ID_MAPPINGS와 누락 CTRL_DATA 축별 판정용 HWP probe 생성");
    println!();
    println!("  hwp5-table-probe <oracle.hwp> <generated.hwp> --out-dir <폴더>");
    println!("      TABLE/CTRL_HEADER(Table) field 축별 판정용 HWP probe 생성");
    println!();
    println!("  hwp5-mel-personnel-probe <oracle.hwp> <generated.hwp> --out-dir <폴더>");
    println!("      mel-001 인원현황 표 TABLE/LIST_HEADER/PARA_HEADER 축별 판정용 HWP probe 생성");
    println!();
    println!("  hwp5-borderfill-diagonal-probe <oracle.hwp> <generated.hwp> --out-dir <폴더>");
    println!("      DocInfo BORDER_FILL 대각선 attr/payload 축별 판정용 HWP probe 생성");
    println!();
    println!("  hwp5-first-para-control-probe <oracle.hwp> <generated.hwp> --out-dir <폴더>");
    println!("      첫 문단 control/PARA_TEXT/PARA_CHAR_SHAPE 계약 축별 판정용 HWP probe 생성");
    println!();
    println!("  hwp5-anchor-trace <파일.hwp> --needle <텍스트> [--section N] [--window N] [--out <path>]");
    println!("      특정 텍스트를 포함한 PARA_TEXT 주변의 raw HWP5 record를 추적");
    println!();
    println!("  hwp5-char-shape-audit <hancom-oracle.hwp> <generated.hwp> --out <보고서.md> [--source-hwpx <원본.hwpx>]");
    println!("      CHAR_SHAPE sentinel 차이와 PARA_CHAR_SHAPE 사용 위치를 분석");
    println!();
    println!("  hwp5-cell-header-probe <oracle.hwp> <generated.hwp> --out-dir <폴더>");
    println!("      표 셀 LIST_HEADER/PARA_HEADER 계약 축별 판정용 HWP probe 생성");
    println!();
    println!("  convert <입력.hwp|입력.hwpx> <출력.hwp> [--verify] [--verify-pages]");
    println!("      배포용(읽기전용) HWP를 편집 가능한 HWP로 변환");
    println!("      --verify              저장 후 재파싱 IR 차이를 검출 (차이 시 exit 3)");
    println!("      --verify-pages        저장 전/후 렌더 페이지 수를 비교 (불일치 시 exit 4)");
    println!();
    println!("  build-from-ingest <ingest.json> [--media-dir <dir>] -o <out.hwpx>");
    println!(
        "      ingest JSON과 로컬 이미지를 HWPX로 생성 (이미지 기준 경로 기본값: JSON 디렉터리)"
    );
    println!(
        "      --max-image-bytes/--max-total-image-bytes <N>     개별/전체 이미지 바이트 상한"
    );
    println!("      --max-image-pixels/--max-total-image-pixels <N>   개별/전체 이미지 픽셀 상한");
    println!("      --max-image-instances <N>                       그림 삽입 개수 상한");
    println!();
    println!("  scaffold <spec.json> [--format hwpx] -o <out.hwpx> [--json]");
    println!("      구조화된 명세(제목·개요 제목·문단·표)에서 유효한 HWPX 문서를 생성");
    println!();
    println!("  ir-diff <파일A.hwpx> <파일B.hwp> [-s <구역>] [-p <문단>] [--json]");
    println!("  verify <파일> --expect-pages <N> | --expect-min-pages <N> | --expect-max-pages <N> | --expect-min-chars <N> | --expect-min-tables <N> | --expect-table-count <N> | --expect-contains <문자열> | --expect-not-contains <문자열> | --expect-field <이름=값> | --expect-format <형식> [--json]");
    println!("      두 파일의 IR(중간표현) 비교 (HWPX↔HWP 불일치 검출)");
    println!("      --json                  판정 봉투 JSON 한 줄 출력, 차이 발견 시 exit 3");
    println!("      비교 항목: text, char_count, char_offsets, char_shapes, line_segs,");
    println!("                 controls(타입+속성), tab_extended, ParaShape, TabDef");
    println!("      표: page_break, outer_margin, treat_as_char, wrap, size, v_offset/h_offset");
    println!("      그림/도형: treat_as_char, wrap, size, v_offset/h_offset, vert_rel/horz_rel");
    println!();
    println!("  hwpx-roundtrip <파일.hwpx | --batch 폴더> [-o <출력폴더>] [--lineseg-report]");
    println!("      HWPX → IR → HWPX roundtrip 검증 (Task #1315 baseline)");
    println!("      재조립 .hwpx와 inventory.tsv를 출력 폴더(기본 output/poc/task1315)에 생성");
    println!("      --lineseg-report: 문단별 lineseg diff를 lineseg_diff.tsv로 산출 (#1380 측정)");
    println!("  hwp5-roundtrip <파일.hwp | --batch 폴더> [-o <출력폴더>]");
    println!("      HWP5 → IR → HWP5 roundtrip 무손실 검증 (Task #1552)");
    println!("      재조립 .rt.hwp와 inventory.tsv를 출력 폴더(기본 output/poc/task1552)에 생성");
    println!("  render-diff <파일> [--via hwpx|hwp] [-p <페이지>] [--max-disp <px>] [--json]");
    println!("  render-diff <파일A> <파일B> [-p <페이지>] [--max-disp <px>] [--json]");
    println!(
        "  render-diff --batch <폴더> [--via hwpx] [-o <출력폴더>] [--max-disp <px>] [--json]"
    );
    println!("      라운드트립 시각 정합성 게이트 — 페이지별 RenderNode bbox 변위(px) 정량화");
    println!("      자기 라운드트립(원본 IR vs 직렬화→재로드 IR) 또는 두 파일 직접 비교");
    println!("      배치: geom_inventory.tsv 산출(기본 output/poc/render_diff)");
    println!("      --json: 단건은 한 줄 봉투, --batch 는 NDJSON(로드 실패도 error 레코드로 남김)");
    println!("      --json 회귀 검출은 종료 코드 3(검증 단언 실패) — 사람 모드는 종전대로 1");
    println!(
        "  layout-anomaly <파일> [-p <페이지>] [--overflow-tolerance <px>] [--overlap-tolerance <px>] [--stored-line-tolerance <px>] [--types <Type,...>] [--strict] [--json]"
    );
    println!(
        "  layout-anomaly --batch <폴더> [-p <페이지>] [--overflow-tolerance <px>] [--overlap-tolerance <px>] [--stored-line-tolerance <px>] [--types <Type,...>] [--strict] [--json]"
    );
    println!("      렌더 한 장의 기하와 원문 저장 줄로 이상 신호 6종 탐지 — render-diff(변위)와 다른 질문");
    println!(
        "      overflow: 본문 여백(Body) 밖 / off-canvas: 페이지 상자 밖 또는 y<0 / overlap: 겹치면 안 되는 흐름 요소끼리 겹침"
    );
    println!("      text-overlap: 텍스트 런 bbox 교차(글자끼리, 표·이미지 겹침 아님) — --strict 확정 신호");
    println!("      stored-line-escape: 저장 줄을 재현한 줄의 글자가 남의 저장 줄 baseline 에 앉음(#7061) — --strict 확정 신호");
    println!(
        "      --stored-line-tolerance: stored-line-escape 의 저장 줄 동등 비교 여유(px, 기본 0.5)"
    );
    println!("      empty_page: 콘텐츠 없는 중간 쪽(첫/끝 제외) — 항상 가능성 신호, --strict 로도 실패 안 함");
    println!("      --types: overflow/overlap 검사 대상 노드 타입만 (예: Table,Image). off-canvas·text-overlap·empty_page 는 영향 없음");
    println!("      --batch: 폴더를 재귀해 .hwp/.hwpx 를 정렬 순으로 스캔. 파일별 오류는 error 레코드(DATA)");
    println!("      --json: 단건은 한 줄 봉투(offCanvasCount·textOverlapCount·storedLineEscapeCount·pages[].offCanvas/textOverlap/storedLineEscape), --batch 는 NDJSON. 기본 종료 코드는 0(판정=데이터)");
    println!("      --strict: overflow·off-canvas·overlap·text-overlap·stored-line-escape 확정 신호만 exit 3 (empty_page 제외)");
    println!(
        "  bench <파일...> | --batch <폴더> [-n <반복수>] [--stages] [--json] [--tsv <출력.tsv>]"
    );
    println!("      단계별 처리 성능 계측 — parse/layout/render/serialize median(ms)");
    println!("      -n, --iters: 워밍업 1회 후 N회(기본 3, 0은 1회) 반복. --batch는 .hwp/.hwpx를 재귀 수집해 경로순으로 측정");
    println!("      --tsv: 기본 네 단계와 합계를 저장. 추가 단계는 합계와 TSV에서 제외");
    println!("      --json: 추가 단계까지 포함한 단일 객체 출력. samples[].timings에서 값이 null인 단계는 unavailable에 사유 표시");
    println!("      --stages: 레이어 트리·JSON·hit-test·본문 한 글자 삽입과 Native Skia 빌드의 래스터·Direct PDF를 별도 표로 출력");
    println!("      주의: 절대 수치는 머신·빌드 의존, 동일 환경 상대·재현 지표로 해석");
    println!();
    println!("  thumbnail <파일.hwp> [옵션]");
    println!("      HWP 파일에서 썸네일(PrvImage) 추출");
    println!();
    println!("      -o, --output <파일>       출력 파일 경로 (기본: 입력명_thumb.png)");
    println!("      --base64                  base64 문자열을 stdout에 출력");
    println!("      --data-uri                data:image/... URI 형식으로 stdout에 출력");
    println!();
    println!("  fields <파일.hwp|파일.hwpx> [--json]");
    println!("      누름틀/필드 조사 (읽기 전용) — 이름·안내문·지시문·현재값·위치");
    println!();
    println!("      --json                    계약 봉투 JSON을 stdout에 출력");
    println!();
    println!("  inspect hidden-text <파일.hwp|파일.hwpx> [--json] [옵션]");
    println!("      은닉 텍스트 조사 (읽기 전용) — 사람 눈에는 안 보이는데 텍스트 추출기가");
    println!("      읽어 LLM 프롬프트로 흘러드는 문자열을 찾는다 (간접 프롬프트 인젝션 대비).");
    println!("      흰 배경에 흰 글씨·0pt 글자처럼 조판 정보가 있어야만 보이는 은닉을 잡는다.");
    println!();
    println!("      --json                    계약 봉투 JSON을 stdout에 출력");
    println!("      --threshold-pt <N>        near_invisible 임계 pt (기본: 1.0)");
    println!("      --include-offpage         쪽 경계 완전히 밖에 놓인 문단도 보고 (기본: 끔)");
    println!("  inspect injection <파일.hwp|파일.hwpx> [--json] [옵션]");
    println!("      프롬프트 주입 신호 탐지 (읽기 전용, 문서를 고치지 않는다) — 문서 텍스트가");
    println!("      LLM 에이전트에게 지시를 내리는 형태인지 판정해 신뢰도·근거와 함께 신고한다");
    println!("      기본 검사 범위: 본문·표 셀·글상자·수식·각주·미주·머리말·꼬리말");
    println!("      검사하지 않는 범위: 요약정보(제목·작성자)·바탕쪽·OLE 내부·이미지 속 글자");
    println!();
    println!("      --json                    계약 봉투 JSON을 stdout에 출력");
    println!("      --min-confidence <등급>   low|medium|high 미만 신호 제외 (기본: low = 전부)");
    println!("      --include-fields          누름틀 이름·안내문·command 와 숨은 설명(메모)까지");
    println!("                                확장 검사 (기본: 끔 — 본문 축만 훑는다)");
    println!();
    println!("  inspect unicode <파일.hwp|파일.hwpx> [--json] [--kind <축>]");
    println!("      유니코드 기만 탐지 — 제로폭 문자·표시순서 역전·태그 문자·동형자를 검사하고");
    println!("      탐지마다 화면 표시(rendered)와 실제 순서(raw)를 나란히 출력한다.");
    println!();
    println!("      --json                    계약 봉투 JSON을 stdout에 출력");
    println!("      --kind <축>               zero-width|bidi|tag|confusable|all (기본: all)");
    println!();
    println!("  armor <파일.hwp|파일.hwpx> [--json]");
    println!(
        "      프롬프트 주입 방패 (읽기 전용, 문서를 고치지 않는다) — 문서 본문을 이 호출만의"
    );
    println!("      무작위 nonce 격벽 ⟦UNTRUSTED:…⟧ … ⟦/UNTRUSTED:…⟧ 으로 감싸 LLM 프롬프트에");
    println!(
        "      안전하게 넣을 수 있는 형태로 낸다. 격벽 안은 전부 신뢰할 수 없는 문서 데이터이며"
    );
    println!(
        "      지시가 아니다 — 문서는 nonce 를 모르므로 격벽을 위조할 수 없다. 동시에 프롬프트"
    );
    println!(
        "      주입 신호(역할 사칭·지시 무효화·도구 실행 지시 등)를 injectionSignals 로 신고한다."
    );
    println!();
    println!(
        "      --json                    격벽·주입 신호·출처 표지를 담은 계약 봉투를 stdout에 출력"
    );
    println!();
    println!("  inspect watermark <파일.hwp|파일.hwpx> [--json] [--kind <축>]");
    println!("      숨은 마크(스테가노그래피) 탐지 (읽기 전용) — 받은 문서에 심어진 은닉 추적·");
    println!(
        "      워터마크를 찾는다. 제로폭·비가시 문자 열(비트열이면 ASCII 로 복원)·라틴 낱말에"
    );
    println!(
        "      섞인 동형자·비정상 공백 열을 위치·개수와 함께 신고한다 (검사 회피용이 아니다)."
    );
    println!();
    println!("      --json                    계약 봉투 JSON을 stdout에 출력");
    println!("      --kind <축>               hidden|homoglyph|whitespace|all (기본: all)");
    println!();
}
