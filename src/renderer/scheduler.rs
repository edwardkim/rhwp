//! 렌더링 스케줄러 (Observer + Worker 패턴)
//!
//! - **RenderObserver**: 뷰포트 변경, 줌 변경, 문서 변경 등의 이벤트를 감지
//! - **RenderWorker**: 렌더링 작업을 우선순위에 따라 실행
//! - **RenderScheduler**: Observer와 Worker를 연결하여 효율적인 렌더링을 조율

use std::collections::BTreeMap;

use super::render_tree::{BoundingBox, PageRenderTree};

/// 렌더링 작업 우선순위
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RenderPriority {
    /// 즉시 렌더링 (현재 뷰포트 내 페이지)
    Immediate = 0,
    /// 사전 렌더링 (뷰포트 인접 페이지)
    Prefetch = 1,
    /// 백그라운드 렌더링 (나머지 페이지)
    Background = 2,
}

/// 렌더링 작업 상태
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    /// 대기 중
    Pending,
    /// 렌더링 중
    InProgress,
    /// 완료
    Completed,
    /// 취소됨
    Cancelled,
}

/// 렌더링 작업
#[derive(Debug)]
pub struct RenderTask {
    /// 작업 ID
    pub id: u32,
    /// 대상 페이지 인덱스
    pub page_index: u32,
    /// 우선순위
    pub priority: RenderPriority,
    /// 작업 상태
    pub status: TaskStatus,
}

impl RenderTask {
    pub fn new(id: u32, page_index: u32, priority: RenderPriority) -> Self {
        Self {
            id,
            page_index,
            priority,
            status: TaskStatus::Pending,
        }
    }
}

/// 뷰포트 정보
#[derive(Debug, Clone, Default)]
pub struct Viewport {
    /// 뷰포트 X 오프셋 (스크롤 위치)
    pub scroll_x: f64,
    /// 뷰포트 Y 오프셋 (스크롤 위치)
    pub scroll_y: f64,
    /// 뷰포트 폭
    pub width: f64,
    /// 뷰포트 높이
    pub height: f64,
    /// 줌 배율 (1.0 = 100%)
    pub zoom: f64,
}

impl Viewport {
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            scroll_x: 0.0,
            scroll_y: 0.0,
            width,
            height,
            zoom: 1.0,
        }
    }

    /// 뷰포트 영역을 BoundingBox로 반환
    pub fn as_bbox(&self) -> BoundingBox {
        BoundingBox::new(self.scroll_x, self.scroll_y, self.width, self.height)
    }
}

/// 렌더 옵져버 이벤트 종류
#[derive(Debug, Clone)]
pub enum RenderEvent {
    /// 뷰포트 변경 (스크롤, 리사이즈)
    ViewportChanged(Viewport),
    /// 줌 변경
    ZoomChanged(f64),
    /// 문서 내용 변경 (특정 페이지)
    ContentChanged(u32),
    /// 전체 무효화 요청
    InvalidateAll,
}

/// 렌더 옵져버 트레이트
///
/// 뷰포트, 줌, 문서 변경 등의 이벤트를 감지하여
/// 스케줄러에 렌더링 작업을 요청한다.
pub trait RenderObserver {
    /// 이벤트 발생 시 호출
    fn on_event(&mut self, event: &RenderEvent);

    /// 현재 뷰포트 내에서 보이는 페이지 인덱스 목록 반환
    fn visible_pages(&self) -> Vec<u32>;

    /// 프리페치 대상 페이지 인덱스 목록 반환
    fn prefetch_pages(&self) -> Vec<u32>;
}

/// 렌더 워커 트레이트
///
/// 실제 렌더링 작업을 수행한다.
/// 백엔드(Canvas/SVG/HTML)에 따라 구현이 다르다.
pub trait RenderWorker {
    /// 한 페이지의 렌더 트리를 렌더링한다.
    fn render_page(&mut self, tree: &PageRenderTree) -> Result<(), RenderError>;

    /// 렌더링 결과를 캐시에서 가져온다.
    fn get_cached(&self, page_index: u32) -> Option<&PageRenderTree>;

    /// 캐시를 무효화한다.
    fn invalidate_cache(&mut self, page_index: u32);
}

/// 렌더링 오류
#[derive(Debug)]
pub enum RenderError {
    /// 렌더 트리가 비어있음
    EmptyTree,
    /// 백엔드 오류
    BackendError(String),
    /// 캐시 미스
    CacheMiss(u32),
}

/// 렌더링 스케줄러
///
/// Observer가 감지한 이벤트를 기반으로 RenderTask를 생성하고
/// 우선순위에 따라 Worker에게 작업을 배분한다.
pub struct RenderScheduler {
    /// 쪽마다 활성 작업을 하나만 유지한다.
    task_queue: BTreeMap<u32, QueuedTask>,
    /// 다음 작업 ID
    next_task_id: u32,
    /// 현재 뷰포트
    viewport: Viewport,
    /// 배율 1에서의 페이지별 상단·하단 Y 경계
    page_bounds: Vec<(f64, f64)>,
    /// 페이지 간 간격 (px)
    page_gap: f64,
    /// 프리페치 범위 (뷰포트 위/아래 페이지 수)
    prefetch_range: u32,
    /// 총 페이지 수
    total_pages: u32,
}

struct QueuedTask {
    task: RenderTask,
    /// 뷰포트 밖에서도 유지해야 하는 문서 변경 작업이다.
    explicit: bool,
}

impl RenderScheduler {
    pub fn new(total_pages: u32) -> Self {
        Self {
            task_queue: BTreeMap::new(),
            next_task_id: 0,
            viewport: Viewport::new(0.0, 0.0),
            page_bounds: Vec::new(),
            page_gap: 10.0,
            prefetch_range: 2,
            total_pages,
        }
    }

    /// 페이지 높이 목록으로 오프셋 계산
    pub fn set_page_heights(&mut self, heights: &[f64]) {
        self.page_bounds.clear();
        let mut top = 0.0;
        self.page_bounds.extend(heights.iter().map(|&height| {
            let bottom = top
                + if height.is_finite() {
                    height.max(0.0)
                } else {
                    0.0
                };
            let bounds = (top, bottom);
            top = bottom + self.page_gap;
            bounds
        }));
    }

    pub(crate) fn zoom(&self) -> f64 {
        self.viewport.zoom
    }

    /// 뷰포트 업데이트 및 작업 스케줄링
    pub fn update_viewport(&mut self, viewport: Viewport) {
        self.viewport = viewport;
        self.schedule_visible_pages();
    }

    /// 줌 변경 처리
    pub fn update_zoom(&mut self, zoom: f64) {
        if !zoom.is_finite() || zoom <= 0.0 || zoom == self.viewport.zoom {
            return;
        }
        self.viewport.zoom = zoom;
        // 화면 기준 작업을 갱신할 때 문서 변경으로 예약한 작업을 보존한다.
        self.schedule_visible_pages();
    }

    /// 특정 페이지 무효화
    pub fn invalidate_page(&mut self, page_index: u32) {
        if page_index >= self.total_pages {
            return;
        }
        let priority = self.page_priority(page_index);
        self.enqueue_task(page_index, priority, true);
    }

    /// 현재 뷰포트에서 보이는 페이지 인덱스 목록
    pub fn visible_pages(&self) -> Vec<u32> {
        let zoom = self.viewport.zoom;
        if self.viewport.height <= 0.0
            || !self.viewport.height.is_finite()
            || !self.viewport.scroll_y.is_finite()
            || !zoom.is_finite()
            || zoom <= 0.0
        {
            return Vec::new();
        }

        let vp_top = self.viewport.scroll_y / zoom;
        let vp_bottom = (self.viewport.scroll_y + self.viewport.height) / zoom;
        let start = self
            .page_bounds
            .partition_point(|&(_, bottom)| bottom <= vp_top);
        self.page_bounds[start..]
            .iter()
            .take_while(|&&(top, _)| top < vp_bottom)
            .enumerate()
            .filter(|(_, (top, bottom))| top < bottom)
            .map(|(index, _)| (start + index) as u32)
            .collect()
    }

    /// 다음에 처리할 작업 가져오기 (우선순위 순)
    pub fn next_task(&mut self) -> Option<&RenderTask> {
        self.task_queue
            .values()
            .map(|queued| &queued.task)
            .filter(|task| task.status == TaskStatus::Pending)
            .min_by_key(|task| (task.priority, task.id))
    }

    /// 작업 완료 마킹
    pub fn complete_task(&mut self, task_id: u32) {
        if let Some(queued) = self
            .task_queue
            .values_mut()
            .find(|queued| queued.task.id == task_id)
        {
            queued.task.status = TaskStatus::Completed;
        }
    }

    /// 완료/취소된 작업 정리
    pub fn cleanup_tasks(&mut self) {
        self.task_queue.retain(|_, queued| {
            matches!(
                queued.task.status,
                TaskStatus::Pending | TaskStatus::InProgress
            )
        });
    }

    /// 대기 중인 작업 수
    pub fn pending_count(&self) -> usize {
        self.task_queue
            .values()
            .filter(|queued| queued.task.status == TaskStatus::Pending)
            .count()
    }

    fn viewport_priorities(&self) -> BTreeMap<u32, RenderPriority> {
        let mut priorities = BTreeMap::new();
        for page in self.visible_pages() {
            priorities.insert(page, RenderPriority::Immediate);
            let start = page.saturating_sub(self.prefetch_range);
            let end = page
                .saturating_add(self.prefetch_range)
                .saturating_add(1)
                .min(self.total_pages);
            for candidate in start..end {
                priorities
                    .entry(candidate)
                    .or_insert(RenderPriority::Prefetch);
            }
        }
        priorities
    }

    /// 뷰포트 작업을 갱신하되 실행 중인 작업과 명시적 문서 변경 작업은 보존한다.
    fn schedule_visible_pages(&mut self) {
        let mut priorities = self.viewport_priorities();
        self.cleanup_tasks();
        self.task_queue.retain(|page, queued| {
            if let Some(priority) = priorities.remove(page) {
                queued.task.priority = priority;
                return true;
            }
            if queued.explicit || queued.task.status == TaskStatus::InProgress {
                queued.task.priority = RenderPriority::Background;
                return true;
            }
            false
        });

        for (page, priority) in priorities {
            self.enqueue_task(page, priority, false);
        }
    }

    fn enqueue_task(&mut self, page_index: u32, priority: RenderPriority, explicit: bool) {
        let id = self.next_task_id;
        self.next_task_id += 1;
        self.task_queue.insert(
            page_index,
            QueuedTask {
                task: RenderTask::new(id, page_index, priority),
                explicit,
            },
        );
    }

    fn cancel_pending_tasks(&mut self) {
        self.task_queue
            .retain(|_, queued| queued.task.status == TaskStatus::InProgress);
    }

    /// 페이지의 렌더링 우선순위 결정
    fn page_priority(&self, page_index: u32) -> RenderPriority {
        let visible = self.visible_pages();
        if visible.contains(&page_index) {
            RenderPriority::Immediate
        } else {
            // 인접 페이지이면 Prefetch
            let near_visible = visible
                .iter()
                .any(|&v| page_index.abs_diff(v) <= self.prefetch_range);
            if near_visible {
                RenderPriority::Prefetch
            } else {
                RenderPriority::Background
            }
        }
    }
}

impl RenderObserver for RenderScheduler {
    fn on_event(&mut self, event: &RenderEvent) {
        match event {
            RenderEvent::ViewportChanged(vp) => {
                self.update_viewport(vp.clone());
            }
            RenderEvent::ZoomChanged(zoom) => {
                self.update_zoom(*zoom);
            }
            RenderEvent::ContentChanged(page_idx) => {
                self.invalidate_page(*page_idx);
            }
            RenderEvent::InvalidateAll => {
                self.cancel_pending_tasks();
                self.schedule_visible_pages();
            }
        }
    }

    fn visible_pages(&self) -> Vec<u32> {
        self.visible_pages()
    }

    fn prefetch_pages(&self) -> Vec<u32> {
        self.viewport_priorities()
            .into_iter()
            .filter_map(|(page, priority)| (priority == RenderPriority::Prefetch).then_some(page))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_priority_order() {
        assert!(RenderPriority::Immediate < RenderPriority::Prefetch);
        assert!(RenderPriority::Prefetch < RenderPriority::Background);
    }

    #[test]
    fn test_render_task_creation() {
        let task = RenderTask::new(0, 5, RenderPriority::Immediate);
        assert_eq!(task.page_index, 5);
        assert_eq!(task.status, TaskStatus::Pending);
    }

    #[test]
    fn test_viewport() {
        let vp = Viewport::new(800.0, 600.0);
        assert!((vp.width - 800.0).abs() < 0.01);
        assert!((vp.zoom - 1.0).abs() < 0.01);
        let bbox = vp.as_bbox();
        assert!((bbox.width - 800.0).abs() < 0.01);
    }

    #[test]
    fn test_scheduler_creation() {
        let scheduler = RenderScheduler::new(10);
        assert_eq!(scheduler.pending_count(), 0);
        assert_eq!(scheduler.total_pages, 10);
    }

    #[test]
    fn test_scheduler_visible_pages() {
        let mut scheduler = RenderScheduler::new(5);
        // 각 페이지 높이 1000px, 간격 10px
        scheduler.set_page_heights(&[1000.0, 1000.0, 1000.0, 1000.0, 1000.0]);
        scheduler.update_viewport(Viewport {
            scroll_x: 0.0,
            scroll_y: 0.0,
            width: 800.0,
            height: 600.0,
            zoom: 1.0,
        });
        let visible = RenderScheduler::visible_pages(&scheduler);
        assert!(visible.contains(&0));
    }

    #[test]
    fn test_scheduler_enqueue_on_viewport_change() {
        let mut scheduler = RenderScheduler::new(5);
        scheduler.set_page_heights(&[1000.0, 1000.0, 1000.0, 1000.0, 1000.0]);
        scheduler.update_viewport(Viewport::new(800.0, 600.0));
        // 보이는 페이지에 대한 Immediate 작업이 생겨야 함
        assert!(scheduler.pending_count() > 0);
    }

    #[test]
    fn test_scheduler_task_lifecycle() {
        let mut scheduler = RenderScheduler::new(3);
        scheduler.set_page_heights(&[500.0, 500.0, 500.0]);
        scheduler.update_viewport(Viewport::new(800.0, 600.0));

        // 작업 가져오기
        let task_id = scheduler.next_task().map(|t| t.id);
        assert!(task_id.is_some());

        // 작업 완료
        scheduler.complete_task(task_id.unwrap());

        // 정리
        let before = scheduler.task_queue.len();
        scheduler.cleanup_tasks();
        // 완료된 작업은 제거됨
        assert!(
            scheduler.task_queue.len() < before
                || scheduler
                    .task_queue
                    .values()
                    .all(|queued| queued.task.status != TaskStatus::Completed)
        );
    }

    #[test]
    fn test_scheduler_invalidate_page() {
        let mut scheduler = RenderScheduler::new(5);
        scheduler.set_page_heights(&[1000.0; 5]);
        scheduler.update_viewport(Viewport::new(800.0, 600.0));
        let _initial_count = scheduler.pending_count();

        scheduler.invalidate_page(0);
        // 무효화 후 다시 작업이 추가됨
        assert!(scheduler.pending_count() > 0);
    }

    #[test]
    fn test_observer_trait() {
        let mut scheduler = RenderScheduler::new(3);
        scheduler.set_page_heights(&[500.0, 500.0, 500.0]);

        // Observer 트레이트로 이벤트 처리
        let event = RenderEvent::ViewportChanged(Viewport::new(800.0, 600.0));
        scheduler.on_event(&event);
        assert!(scheduler.pending_count() > 0);

        // 줌 변경
        let event = RenderEvent::ZoomChanged(1.5);
        scheduler.on_event(&event);

        // 전체 무효화
        let event = RenderEvent::InvalidateAll;
        scheduler.on_event(&event);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn viewer_tracks_mixed_pages_and_zoom_after_reopen() {
        use crate::wasm_api::{HwpDocument, HwpViewer};
        use serde_json::Value;

        let mut source = HwpDocument::create_empty();
        source.create_blank_document_native().unwrap();
        source.insert_text_native(0, 0, 0, "First").unwrap();
        source.split_section_native(0, 0, 5).unwrap();
        source.insert_text_native(1, 0, 0, "Second").unwrap();
        let mut spec: Value =
            serde_json::from_str(&source.get_page_def_native(1).unwrap()).unwrap();
        let width = spec["width"].clone();
        spec["width"] = spec["height"].clone();
        spec["height"] = width;
        source.set_page_def_native(1, &spec.to_string()).unwrap();
        for bytes in [source.export_hwp().unwrap(), source.export_hwpx().unwrap()] {
            let document = HwpDocument::from_bytes(&bytes).unwrap();
            let height = |pg| {
                let content: Value =
                    serde_json::from_str(&document.get_page_info_native(pg).unwrap()).unwrap();
                content["height"].as_f64().unwrap()
            };
            let (first, second) = (height(0), height(1));
            assert!(first > second);
            let mut viewer = HwpViewer::new(document);
            let first_page_svg = viewer.render_page_svg(0).unwrap();
            let second_page_svg = viewer.render_page_svg(1).unwrap();
            viewer.update_viewport(0.0, first + 30.0, 800.0, 120.0);
            assert_eq!(viewer.visible_pages(), [1]);
            viewer.update_viewport(0.0, first + 1.0, 800.0, 2.0);
            assert!(viewer.visible_pages().is_empty());
            viewer.update_viewport(0.0, first + 11.0 + second, 800.0, 120.0);
            assert!(viewer.visible_pages().is_empty());
            viewer.set_zoom(2.0);
            viewer.update_viewport(0.0, first + 30.0, 800.0, 120.0);
            assert_eq!(viewer.visible_pages(), [0]);
            viewer.update_viewport(0.0, (first + 30.0) * 2.0, 800.0, 120.0);
            assert_eq!(viewer.visible_pages(), [1]);
            viewer.set_zoom(0.0);
            viewer.update_viewport(0.0, (first + 30.0) * 2.0, 800.0, 120.0);
            assert_eq!(viewer.visible_pages(), [1]);
            assert_eq!(viewer.page_count(), 2);
            assert_eq!(viewer.render_page_svg(0).unwrap(), first_page_svg);
            assert_eq!(viewer.render_page_svg(1).unwrap(), second_page_svg);
        }
    }

    fn scroll(scheduler: &mut RenderScheduler, page: u32) {
        scheduler.update_viewport(Viewport {
            scroll_y: page as f64 * 110.0 + 1.0,
            ..Viewport::new(800.0, 20.0)
        });
    }
    #[test]
    fn scroll_keeps_only_nearby_tasks_and_promotes_the_visible_page() {
        let mut scheduler = RenderScheduler::new(1_000);
        scheduler.set_page_heights(&vec![100.0; 1_000]);
        scroll(&mut scheduler, 0);
        for page in 1..1_000 {
            scroll(&mut scheduler, page);
        }
        let next = scheduler.next_task().unwrap();
        assert_eq!(
            (next.page_index, next.priority),
            (999, RenderPriority::Immediate)
        );
        assert_eq!(scheduler.pending_count(), 3);
    }
    #[test]
    fn offscreen_explicit_invalidation_survives_scroll_without_duplicates() {
        let mut scheduler = RenderScheduler::new(1_000);
        scheduler.set_page_heights(&vec![100.0; 1_000]);
        scroll(&mut scheduler, 0);
        scheduler.invalidate_page(50);
        let stale_id = scheduler.task_queue[&50].task.id;
        for _ in 0..25 {
            scheduler.invalidate_page(50);
        }
        scheduler.invalidate_page(1_000);
        scheduler.complete_task(stale_id);
        scheduler.update_zoom(1.5);
        scroll(&mut scheduler, 999);
        assert_eq!(scheduler.pending_count(), 4);
        for page in [999, 997, 998, 50] {
            let next = scheduler.next_task().unwrap();
            assert_eq!(next.page_index, page);
            let id = next.id;
            scheduler.complete_task(id);
        }
        assert!(scheduler.next_task().is_none());
    }
}
