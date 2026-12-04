// rhwp-studio-desktop: 페이지 스크립트보다 먼저 실행되는 초기화 스크립트.
//
// 1) window.launchQueue — 탐색기에서 더블클릭한 문서를 studio 의 PWA 파일 처리 경로
//    (installPwaFileHandling)로 넘긴다. 핸들의 createWritable 은 같은 파일에 덮어쓰므로
//    "저장"이 원본 파일로 돌아간다.
// 2) 창 닫기 — Rust 가 닫기를 막고 __rhwpDesktopClose() 를 부른다. studio 의
//    beforeunload 핸들러가 dirty 상태를 알려 주면 확인 후 닫는다.
(function () {
  'use strict';
  const invoke = (cmd, args) => window.__TAURI_INTERNALS__.invoke(cmd, args);

  // studio 의 PWA 서비스 워커는 데스크톱에서는 필요 없고(파일이 앱 안에 들어 있다), 남아
  // 있으면 앱을 업데이트해도 예전 화면 코드를 계속 내준다. 등록을 막고, 이미 등록된 것은
  // 지운 뒤 그 워커가 이 페이지를 내줬다면 한 번 새로 고친다.
  if ('serviceWorker' in navigator) {
    const sw = navigator.serviceWorker;
    try {
      // 거부하면 registerSW 가 처리하지 않은 거부 오류를 남기므로, 끝나지 않는 약속을 준다.
      sw.register = () => new Promise(() => {});
    } catch { /* read-only in some engines */ }
    sw.getRegistrations().then(async (regs) => {
      if (regs.length === 0) return;
      await Promise.all(regs.map((r) => r.unregister()));
      if (window.caches) {
        for (const key of await caches.keys()) await caches.delete(key);
      }
      if (sw.controller) location.reload();
    }).catch((error) => console.warn('[rhwp-desktop] service worker cleanup', error));
  }

  function makeLaunchHandle(name) {
    const handle = {
      kind: 'file',
      name,
      async getFile() {
        const buf = await invoke('read_launch_file');
        return new File([buf], name);
      },
      async createWritable() {
        const parts = [];
        return {
          async write(data) { parts.push(data); },
          async close() {
            const bytes = new Uint8Array(await new Blob(parts).arrayBuffer());
            await invoke('write_launch_file', bytes);
          },
        };
      },
      async isSameEntry(other) { return other === handle; },
      async queryPermission() { return 'granted'; },
      async requestPermission() { return 'granted'; },
    };
    return handle;
  }

  // WebView2(Chromium)에는 내장 launchQueue 가 있지만 설치된 PWA 가 아니라서 아무 파일도
  // 넘겨주지 않는다. 항상 덮어쓴다.
  Object.defineProperty(window, 'launchQueue', {
    configurable: true,
    value: {
      setConsumer(consumer) {
        invoke('launch_file_name').then((name) => {
          if (name) consumer({ files: [makeLaunchHandle(name)] });
        }).catch((error) => console.error('[rhwp-desktop] launch file', error));
      },
    },
  });

  // 한/글 Alt+X 끝 — 창 닫기와 같은 경로(저장 확인 포함).
  window.addEventListener('keydown', (e) => {
    if (e.altKey && !e.ctrlKey && !e.shiftKey && !e.metaKey && e.code === 'KeyX') {
      e.preventDefault();
      e.stopPropagation();
      window.__rhwpDesktopClose();
    }
  }, true);

  // 창 제목을 studio 문서 제목(파일명)에 맞춘다 — Ctrl+O 로 다른 문서를 열거나
  // 다른 이름으로 저장해도 작업 표시줄 제목이 따라간다.
  let lastTitle = '';
  const syncTitle = () => {
    const page = document.title || '';
    const title = page === '' || page === 'rhwp-studio'
      ? 'rhwp'
      : page.replace(/ - rhwp-studio$/, '') + ' - rhwp';
    if (title === lastTitle) return;
    lastTitle = title;
    invoke('set_window_title', { title }).catch(() => {});
  };
  const watchTitle = () => {
    syncTitle();
    new MutationObserver(syncTitle).observe(document.head, { subtree: true, childList: true, characterData: true });
  };
  if (document.head) watchTitle();
  else document.addEventListener('DOMContentLoaded', watchTitle, { once: true });

  window.__rhwpDesktopClose = function () {
    // 페이지가 닫기 요청을 받았음을 알린다. 응답이 없으면(스크립트 멈춤) Rust 가
    // 두 번째 닫기 요청에서 창을 강제로 닫는다.
    invoke('close_ack').catch(() => {});
    const probe = new Event('beforeunload', { cancelable: true });
    window.dispatchEvent(probe);
    if (probe.defaultPrevented
        && !window.confirm('저장하지 않은 변경 사항이 있습니다. 저장하지 않고 닫을까요?')) {
      return;
    }
    invoke('confirm_close');
  };
})();
