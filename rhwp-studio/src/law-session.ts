// #8127. 인증이 필요한 배포의 진입 검사. 서버가 검증한 세션만 사용한다.
export interface LawSettings {
  origin: string;
  studioOrigin: string;
  loginPath: string;
}

export type SessionDecision = 'ready' | 'retry' | URL;

function exactOrigin(value: string): string {
  const url = new URL(value);
  const loopback = ['localhost', '127.0.0.1', '[::1]'].includes(url.hostname);
  if (url.origin !== value || (url.protocol !== 'https:' && !(loopback && url.protocol === 'http:'))) {
    throw new Error('Invalid origin');
  }
  return url.origin;
}

function hasUser(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const user = 'user' in value ? value.user : value;
  if (!user || typeof user !== 'object' || !('id' in user)) return false;
  return typeof user.id === 'string' ? user.id.trim().length > 0
    : typeof user.id === 'number' && Number.isSafeInteger(user.id) && user.id > 0;
}

export async function verifyLawSession(
  settings: LawSettings, currentUrl: string, alreadyRedirected: boolean, request: typeof fetch,
): Promise<SessionDecision> {
  try {
    const origin = exactOrigin(settings.origin);
    const studio = new URL(currentUrl);
    if (studio.origin !== exactOrigin(settings.studioOrigin) || studio.username || studio.password) return 'retry';
    const login = new URL(settings.loginPath, origin);
    if (!settings.loginPath.startsWith('/') || login.origin !== origin || login.pathname !== settings.loginPath) {
      return 'retry';
    }
    const response = await request(new URL('/v1/me', origin), {
      credentials: 'include', cache: 'no-store', redirect: 'error',
      signal: AbortSignal.timeout(15000),
    });
    if (response.status === 401 && !alreadyRedirected) {
      login.searchParams.set('returnTo', studio.href);
      return login;
    }
    if (response.status !== 200 || !response.headers.get('content-type')?.toLowerCase().startsWith('application/json')) {
      return 'retry';
    }
    return hasUser(await response.json()) ? 'ready' : 'retry';
  } catch {
    return 'retry';
  }
}
