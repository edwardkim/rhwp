/** `waitForNextPaint`가 쓰는 브라우저 기능. 검사에서 바꿔 끼운다. */
export interface PaintWaitHost {
  /** `document.hidden` */
  isHidden(): boolean;
  requestFrame(callback: () => void): void;
  setTimer(callback: () => void, ms: number): void;
  /** `visibilitychange`를 듣고, 그만 듣는 함수를 돌려준다. */
  onVisibilityChange(callback: () => void): () => void;
  /** 타이머를 쓰지 않고 이벤트 루프를 한 번 넘긴다. */
  nextTask(callback: () => void): void;
}

export const browserPaintWaitHost: PaintWaitHost = {
  isHidden: () => document.hidden,
  requestFrame: (callback) => { requestAnimationFrame(callback); },
  setTimer: (callback, ms) => { window.setTimeout(callback, ms); },
  onVisibilityChange(callback) {
    document.addEventListener('visibilitychange', callback);
    return () => document.removeEventListener('visibilitychange', callback);
  },
  nextTask(callback) {
    const channel = new MessageChannel();
    channel.port1.onmessage = () => {
      channel.port1.close();
      callback();
    };
    channel.port2.postMessage(null);
  },
};

/**
 * 방금 바꾼 화면(진행률 등)이 그려질 틈을 준다.
 *
 * 숨은 페이지는 그리지 않는다. 프레임은 오지 않고 브라우저가 타이머도 늦추므로(Chromium은
 * 1초에 한 번, 오래 숨으면 더 드물게) 기다리지 않고 이벤트 루프만 한 번 넘긴다 (#10834).
 */
export function waitForNextPaint(host: PaintWaitHost = browserPaintWaitHost): Promise<void> {
  if (host.isHidden()) return new Promise(resolve => host.nextTask(resolve));
  return new Promise((resolve) => {
    let done = false;
    const finish = () => {
      if (done) return;
      done = true;
      stopListening();
      resolve();
    };
    // 기다리는 도중에 숨어도 프레임과 타이머는 제때 오지 않는다.
    const stopListening = host.onVisibilityChange(() => {
      if (host.isHidden()) finish();
    });
    host.setTimer(finish, 50);
    host.requestFrame(() => host.requestFrame(finish));
  });
}
