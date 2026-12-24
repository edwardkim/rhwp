import { verifyLawSession } from './law-session.ts';
import { initI18n, t } from './i18n/index.ts';

const origin = import.meta.env.VITE_RHWP_LAW_ORIGIN;
const studioOrigin = import.meta.env.VITE_RHWP_LAW_STUDIO_ORIGIN;
const loginPath = import.meta.env.VITE_RHWP_LAW_LOGIN_PATH;

if (origin === undefined && studioOrigin === undefined && loginPath === undefined) {
  void import('./main.ts');
} else {
  initI18n();
  const key = 'rhwp.law.redirected';
  const gate = document.createElement('main');
  const message = document.createElement('p');
  const retry = document.createElement('button');
  gate.setAttribute('role', 'status');
  retry.textContent = t('law.retry');
  gate.append(message, retry);
  document.body.inert = true;
  document.body.hidden = true;
  document.body.before(gate);

  async function start(manual: boolean): Promise<void> {
    retry.hidden = true;
    message.textContent = t('law.checking');
    try {
      const redirected = !manual && sessionStorage.getItem(key) === '1';
      const result = await verifyLawSession(
        { origin, studioOrigin, loginPath }, location.href, redirected, window.fetch.bind(window),
      );
      if (result === 'ready') {
        sessionStorage.removeItem(key);
        gate.remove();
        document.body.hidden = false;
        document.body.inert = false;
        void import('./main.ts');
        return;
      }
      if (result instanceof URL) {
        sessionStorage.setItem(key, '1');
        location.replace(result.href);
        return;
      }
    } catch {
      // 저장소 접근 거부와 이동 실패도 편집기를 시작하지 않고 재시도한다.
    }
    message.textContent = t('law.unavailable');
    retry.hidden = false;
    retry.focus();
  }
  retry.onclick = () => void start(true);
  void start(false);
}
