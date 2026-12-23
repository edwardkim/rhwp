import {
  PASSWORD_SAVE_CAPABILITY,
  PasswordSaveError,
  isPasswordSaveMethod,
} from '../../../npm/editor/password-save-contract.js';
import type { PasswordProtectedDocumentExport } from '../../../npm/editor/index.js';
import { StudioCommandError } from '../core/command-error.ts';
import { StudioInitializationError } from '../core/studio-init.ts';
import {
  EMBED_PROTOCOL_VERSION,
  EMBED_CAPABILITIES,
  isConnectAttempt,
  isConnectMessage,
  isRequestAttempt,
  isRequestEnvelope,
  isUsableParentOrigin,
  type EmbedResponseEnvelope,
} from './protocol.ts';
import { routeEmbedRequest, type EmbedRpcHandlers } from './rpc-router.ts';
import { isDocumentAgentError } from '../document-agent/types.ts';

interface EmbedRuntimeOptions {
  hostWindow: Window;
  parentWindow: Window;
  handlers: EmbedRpcHandlers;
  subscribeCommandError?: (listener: (payload: unknown) => void) => () => void;
  subscribeDocumentChanged?: (listener: (payload: unknown) => void) => () => void;
  /** 누름틀 진입·이탈. 클라이언트가 `field-focus-events-v1` 을 협상했을 때만 구독한다. */
  subscribeFieldChanged?: (listener: (payload: unknown) => void) => () => void;
}

type EventSubscriptions = Partial<Record<'documentChanged' | 'fieldChanged' | 'commandError',
  (listener: (payload: unknown) => void) => () => void>>;

function requestsPasswordSave(capabilities: unknown): boolean {
  return Array.isArray(capabilities) && capabilities.includes(PASSWORD_SAVE_CAPABILITY);
}

function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function postPortResponse(port: MessagePort, response: EmbedResponseEnvelope, method?: string): void {
  if (response.result instanceof Uint8Array) {
    const result = response.result.slice();
    port.postMessage({ ...response, result }, [result.buffer]);
  } else if (method === 'exportPasswordProtectedDocument' && response.result) {
    const artifact = response.result as PasswordProtectedDocumentExport;
    const bytes = artifact.bytes.slice();
    port.postMessage({ ...response, result: { ...artifact, bytes } }, [bytes.buffer]);
  } else {
    port.postMessage(response);
  }
}

function releasePort(port: MessagePort | undefined): void {
  if (!port) return;
  port.onmessage = null;
  port.close();
}

function releasePorts(ports: readonly MessagePort[]): void {
  for (const port of ports) releasePort(port);
}

function bindPort(
  port: MessagePort,
  sessionId: string,
  clientCapabilities: readonly string[],
  handlers: EmbedRpcHandlers,
  subscriptions: EventSubscriptions,
): () => void {
  port.onmessage = async ({ data }) => {
    if (!isRequestAttempt(data, sessionId)) return;
    const response: EmbedResponseEnvelope = {
      type: 'rhwp-response', version: EMBED_PROTOCOL_VERSION, sessionId, id: data.id,
    };
    if (!isRequestEnvelope(data, sessionId)) {
      response.error = typeof data.version === 'number'
        && Number.isSafeInteger(data.version)
        && data.version !== EMBED_PROTOCOL_VERSION
        ? {
            code: 'UNSUPPORTED_VERSION',
            message: `Unsupported embed protocol version: ${data.version}`,
            supportedVersions: [EMBED_PROTOCOL_VERSION],
          }
        : { code: 'INVALID_REQUEST', message: 'Invalid embed request.' };
      postPortResponse(port, response);
      return;
    }
    const passwordSave = isPasswordSaveMethod(data.method);
    const requiredCapability = passwordSave ? PASSWORD_SAVE_CAPABILITY : {
      getCommandErrorState: 'command-error-v1',
      getDocumentState: 'document-state-v1',
      getSelectionContext: 'selection-context-v1',
      applyTextCommand: 'document-agent-command-v1',
      revertTextCommand: 'document-agent-command-v1',
      focusTarget: 'target-navigation-v1',
    }[data.method];
    if ((passwordSave && !handlers.passwordSave)
      || (requiredCapability && !clientCapabilities.includes(requiredCapability))) {
      response.error = {
        code: 'UNSUPPORTED_CAPABILITY',
        message: `${requiredCapability} was not negotiated by the client.`,
      };
      postPortResponse(port, response);
      return;
    }
    try {
      response.result = await routeEmbedRequest(data.method, data.params, handlers);
    } catch (error) {
      if (passwordSave) {
        const safe = new PasswordSaveError(error instanceof PasswordSaveError ? error.code : undefined);
        response.error = { code: safe.code, message: safe.message };
        postPortResponse(port, response);
        return;
      }
      const documentAgentError = isDocumentAgentError(error) ? error : null;
      const commandError = error instanceof StudioCommandError && clientCapabilities.includes('command-error-v1')
        ? await error.report : undefined;
      response.error = {
        ...(commandError ? { commandError } : {}),
        code: commandError?.code ?? documentAgentError?.code
          ?? (error instanceof StudioInitializationError ? error.code : 'RPC_ERROR'),
        message: errorText(error),
        ...(typeof documentAgentError?.recovered === 'boolean'
          ? { recovered: documentAgentError.recovered }
          : {}),
      };
    }
    postPortResponse(port, response, data.method);
  };
  port.start();
  port.postMessage({
    type: 'rhwp-connected', version: EMBED_PROTOCOL_VERSION, sessionId,
    capabilities: EMBED_CAPABILITIES.filter(capability =>
      capability !== PASSWORD_SAVE_CAPABILITY
      || (handlers.passwordSave && clientCapabilities.includes(capability))),
  });
  const offs = (Object.keys(subscriptions) as Array<keyof EventSubscriptions>).map((event) =>
    subscriptions[event]!((payload) => {
      port.postMessage({
        type: 'rhwp-event',
        version: EMBED_PROTOCOL_VERSION,
        sessionId,
        event,
        payload,
      });
    }));
  return () => { for (const off of offs) off(); };
}

function rejectConnect(port: MessagePort, attempt: { version: number; sessionId: string }): void {
  port.start();
  port.postMessage({
    type: 'rhwp-connect-error',
    version: EMBED_PROTOCOL_VERSION,
    sessionId: attempt.sessionId,
    error: {
      code: attempt.version === EMBED_PROTOCOL_VERSION
        ? 'UNSUPPORTED_CAPABILITY'
        : 'UNSUPPORTED_VERSION',
      message: attempt.version === EMBED_PROTOCOL_VERSION
        ? '필수 embed capability를 지원하지 않습니다.'
        : `지원하지 않는 embed protocol version: ${attempt.version}`,
      supportedVersions: [EMBED_PROTOCOL_VERSION],
    },
  });
  releasePort(port);
}

async function handleLegacy(
  event: MessageEvent,
  handlers: EmbedRpcHandlers,
): Promise<void> {
  const message = event.data;
  const isHwpctl = message?.type === 'hwpctl-load' && message.data;
  if (!isHwpctl && (message?.type !== 'rhwp-request' || !message.method)) return;
  const method = isHwpctl ? 'loadFile' : message.method;
  const params = isHwpctl ? message : message.params;
  const response: Record<string, unknown> = { type: 'rhwp-response', id: message.id };
  if (isPasswordSaveMethod(method)) {
    const error = new PasswordSaveError('UNSUPPORTED_TRANSPORT');
    response.error = { code: error.code, message: error.message };
    const targetOrigin = isUsableParentOrigin(event.origin) ? event.origin : '*';
    (event.source as WindowProxy | null)?.postMessage(response, { targetOrigin });
    return;
  }
  try {
    if (method === 'applyTextCommand' || method === 'revertTextCommand') {
      throw new Error('Legacy embed transport cannot execute document mutations.');
    }
    const result = await routeEmbedRequest(method, params, handlers, true);
    response.result = result instanceof Uint8Array ? Array.from(result) : result;
  } catch (error) {
    response.error = errorText(error);
  }
  (event.source as WindowProxy | null)?.postMessage(response, { targetOrigin: event.origin });
}

export function installEmbedRuntime(options: EmbedRuntimeOptions): () => void {
  const ports = new Set<MessagePort>();
  const isTopLevelSameWindow = options.parentWindow === options.hostWindow;
  let binding: {
    origin: string;
    sessionId: string;
    port: MessagePort;
    offEvents: () => void;
  } | null = null;
  const onMessage = (event: MessageEvent) => {
    const transferredPorts = Array.from(event.ports);
    // Custom-scheme top-level hosts can transfer a port using a metadata-only
    // handshake. The source identity check still excludes every iframe peer.
    const isTopLevelRequest = isTopLevelSameWindow
      && (event.data?.type === 'rhwp-request'
        || (event.data?.type === 'rhwp-connect' && transferredPorts.length > 0
          && options.handlers.passwordSave && requestsPasswordSave(event.data.capabilities)));
    if (
      event.source !== options.parentWindow
      || (!isUsableParentOrigin(event.origin) && !isTopLevelRequest)
    ) {
      releasePorts(transferredPorts);
      return;
    }
    const port = event.data?.type === 'rhwp-connect' ? transferredPorts.shift() : undefined;
    releasePorts(transferredPorts);
    if (binding && event.origin !== binding.origin) {
      releasePort(port);
      return;
    }
    if (port) {
      if (!isConnectAttempt(event.data)) {
        releasePort(port);
        return;
      }
      if (!isConnectMessage(event.data)) {
        rejectConnect(port, event.data);
        return;
      }
      if (binding) {
        releasePort(port);
        return;
      }
      ports.add(port);
      const capabilities = event.data.capabilities;
      const subscriptions: EventSubscriptions = {};
      if (capabilities.includes('command-error-v1') && options.subscribeCommandError) {
        subscriptions.commandError = options.subscribeCommandError;
      }
      if (capabilities.includes('document-change-events-v1') && options.subscribeDocumentChanged) {
        subscriptions.documentChanged = options.subscribeDocumentChanged;
      }
      if (capabilities.includes('field-focus-events-v1') && options.subscribeFieldChanged) {
        subscriptions.fieldChanged = options.subscribeFieldChanged;
      }
      const offEvents = bindPort(
        port,
        event.data.sessionId,
        capabilities,
        options.handlers,
        subscriptions,
      );
      binding = { origin: event.origin, sessionId: event.data.sessionId, port, offEvents };
      return;
    }
    if (binding && !isPasswordSaveMethod(event.data?.method)) return;
    void handleLegacy(event, options.handlers);
  };
  options.hostWindow.addEventListener('message', onMessage);
  return () => {
    options.hostWindow.removeEventListener('message', onMessage);
    binding?.offEvents();
    for (const port of ports) releasePort(port);
    ports.clear();
    binding = null;
  };
}
