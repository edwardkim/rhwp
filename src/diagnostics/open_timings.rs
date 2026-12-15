//! Native worker의 Open·OpenViewport 요청에만 적용하는 단계별 측정.

/// Timings in microseconds. Unmeasured phases are omitted on the wire.
#[derive(Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeOpenTimings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub styles: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recompose: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagination: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_preparation: Option<u64>,
}

// Each worker owns one thread and runs a single synchronous command at a time.
#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static ACTIVE: std::cell::Cell<Option<NativeOpenTimings>> = const { std::cell::Cell::new(None) };
}

impl NativeOpenTimings {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn capture<T, E>(open: impl FnOnce() -> Result<T, E>) -> Result<(T, Self), E> {
        ACTIVE.set(Some(Self::default()));
        let result = open();
        let timings = ACTIVE.take().unwrap_or_default();
        result.map(|value| (value, timings))
    }

    pub(crate) fn measure<T>(
        field: fn(&mut Self) -> &mut Option<u64>,
        work: impl FnOnce() -> T,
    ) -> T {
        #[cfg(target_arch = "wasm32")]
        let _ = field;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(mut timings) = ACTIVE.take() {
            // Keep nested work (e.g. reflow during font preparation) in its enclosing phase.
            let started = std::time::Instant::now();
            let value = work();
            // A viewport open can compose and paginate several batches before
            // publishing the first page. Record only work done during capture.
            let total = field(&mut timings);
            let micros = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
            *total = Some(total.unwrap_or_default().saturating_add(micros));
            ACTIVE.set(Some(timings));
            return value;
        }
        work()
    }
}
