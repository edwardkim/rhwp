//! 구형 수식의 원 글꼴이 없을 때 쓰는 공통 표시 기하.
//! 한컴 2020·2024 Print의 Type3 메트릭을 사용한다. 직사각형·원과
//! 반원으로 구성하고, 선언 폭에 맞춰 배치한 원점과 자연 em을 구분한다.

use super::{hancom_glyphs::GlyphRun, GlyphOutlineCommand as Command};

/// 한컴 2024 인쇄의 구형 낱글자 빼기 기호. 1em 전진 안에서 수학축은 기준선 위 353/1000em이다.
pub(super) fn minus(fs: f64, baseline: f64) -> Vec<Command> {
    let left = 0.149 * fs;
    let right = 0.861 * fs;
    let top = baseline - 0.377 * fs;
    let bottom = baseline - 0.329 * fs;
    vec![
        Command::Move((left, top)),
        Command::Line((right, top)),
        Command::Line((right, bottom)),
        Command::Line((left, bottom)),
        Command::Close,
    ]
}

impl GlyphRun {
    pub(crate) fn legacy_symbol_ink(
        &self,
        fs: f64,
        baseline: f64,
        source_covers: Option<&dyn Fn(&str, char) -> bool>,
    ) -> Option<Vec<Command>> {
        if self.font_family != super::legacy_glyphs::FONT_FAMILY {
            return None;
        }
        let mut glyphs = self.glyphs.chars();
        let (Some(symbol @ ('…' | '∩' | '∪' | '=')), None) = (glyphs.next(), glyphs.next())
        else {
            return None;
        };
        // 원 face의 공급 여부를 판정하기 전에는 SVG 글꼴 수집용 원문을 보존한다.
        if source_covers?(self.font_family, symbol) {
            return None;
        }
        let [offset] = self.positions.as_slice() else {
            return None;
        };
        let origin = baseline + self.baseline_shift;
        if symbol == '=' {
            // 한컴 2020 Type3의 등호는 1em 슬롯의 수학축 위아래에
            // 너비 750, 굵기 48인 두 획이 있다(1,000단위 기준).
            let left = offset + 0.128 * fs;
            let right = offset + 0.878 * fs;
            let stroke = |top: f64| {
                let bottom = top - 0.048;
                [
                    Command::Move((left, origin - top * fs)),
                    Command::Line((right, origin - top * fs)),
                    Command::Line((right, origin - bottom * fs)),
                    Command::Line((left, origin - bottom * fs)),
                    Command::Close,
                ]
            };
            return Some([0.469, 0.279].into_iter().flat_map(stroke).collect());
        }
        // 아래 점열의 Type3 잉크는 120/1000em 지름, 중심선은 기준선 위 350/1000em.
        // 현대식 LDOTS가 쓰는 한컴바탕 글리프의 밑줄 위치와 다르다.
        if symbol == '…' {
            let radius = fs * 0.06;
            return Some(
                [0.18, 0.50, 0.82]
                    .into_iter()
                    .flat_map(|x| {
                        super::dot_geometry::ellipse(
                            offset + x * fs,
                            origin - 0.35 * fs,
                            radius,
                            radius,
                        )
                    })
                    .collect(),
            );
        }
        Some(set_operator(*offset, origin, fs, symbol == '∪'))
    }
}

fn set_operator(x: f64, baseline: f64, fs: f64, cup: bool) -> Vec<Command> {
    // 양쪽 기둥의 바깥 폭 790, 전체 높이 910, 획 55 (UPM 1000).
    // 원호와 기둥이 만나는 높이를 기준으로 바깥 반원과 안쪽 반원을 잇는다.
    let outer = 0.395;
    let inner = outer - 0.055;
    let stem = 0.910 - outer;
    let center = if cup { 0.288 } else { 0.413 };
    let vertical = if cup { -fs } else { fs };
    let point = |u: f64, v: f64| (x + (0.503 + u) * fs, baseline - center * fs - v * vertical);
    let k = 4.0 * (2.0_f64.sqrt() - 1.0) / 3.0;
    let arc = |r: f64, dir: f64| {
        let a = r * dir;
        [
            Command::Cubic([point(a, k * r), point(k * a, r), point(0.0, r)]),
            Command::Cubic([point(-k * a, r), point(-a, k * r), point(-a, 0.0)]),
        ]
    };
    let mut path = Vec::with_capacity(11);
    path.push(Command::Move(point(outer, -stem)));
    path.push(Command::Line(point(outer, 0.0)));
    path.extend(arc(outer, 1.0));
    path.push(Command::Line(point(-outer, -stem)));
    path.push(Command::Line(point(-inner, -stem)));
    path.push(Command::Line(point(-inner, 0.0)));
    path.extend(arc(inner, -1.0));
    path.push(Command::Line(point(inner, -stem)));
    path.push(Command::Close);
    path
}
