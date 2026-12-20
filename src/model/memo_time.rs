//! HWP 메모 명령은 UTC FILETIME을 하위·상위 DWORD 순으로 저장한다.
use chrono::{DateTime, Local, Utc};

const UNIX_EPOCH_TICKS: i64 = 116_444_736_000_000_000;
const TICKS_PER_SECOND: i64 = 10_000_000;

pub(crate) fn now() -> u64 {
    let time = Utc::now();
    (UNIX_EPOCH_TICKS
        + time.timestamp() * TICKS_PER_SECOND
        + i64::from(time.timestamp_subsec_nanos() / 100)) as u64
}

pub(crate) fn parse_rfc3339(value: &str) -> Option<u64> {
    let time = DateTime::parse_from_rfc3339(value).ok()?;
    let ticks = UNIX_EPOCH_TICKS
        .checked_add(time.timestamp().checked_mul(TICKS_PER_SECOND)?)?
        .checked_add(i64::from(time.timestamp_subsec_nanos() / 100))?;
    u64::try_from(ticks).ok().filter(|ticks| *ticks != 0)
}

fn command_time(command: &str) -> Option<DateTime<Utc>> {
    let mut parts = command.strip_prefix("MEMO/")?.split('/').skip(2);
    let low = parts.next()?.parse::<u32>().ok()?;
    let high = parts.next()?.parse::<u32>().ok()?;
    let ticks = i64::try_from(u64::from(high) << 32 | u64::from(low)).ok()?;
    if ticks == 0 {
        return None;
    }
    let unix_ticks = ticks - UNIX_EPOCH_TICKS;
    DateTime::from_timestamp(
        unix_ticks.div_euclid(TICKS_PER_SECOND),
        (unix_ticks.rem_euclid(TICKS_PER_SECOND) * 100) as u32,
    )
}

pub(crate) fn utc_date(command: &str) -> Option<String> {
    Some(command_time(command)?.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true))
}

pub(crate) fn date(command: &str) -> Option<String> {
    let date = command_time(command)?;
    // 한글 SaveAs는 현지 시각에 리터럴 Z를 붙인다.
    Some(
        date.with_timezone(&Local)
            .format("%Y-%m-%dT%H:%M:%SZ")
            .to_string(),
    )
}
