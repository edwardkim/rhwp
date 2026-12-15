export interface ScreenPageChanges {
  revision: string;
  pageCount: number;
  full: boolean;
  pages: number[];
}

// The cursor belongs to one document and is not an edit revision or a final page count.
export function readScreenPageChanges(document: object | null, since: string): ScreenPageChanges | null {
  const source = document as { getScreenPageChanges?: (since: string) => string } | null;
  if (typeof source?.getScreenPageChanges !== 'function') return null;
  try {
    const reply = JSON.parse(source.getScreenPageChanges(since)) as ScreenPageChanges;
    if (typeof reply.revision !== 'string' || !/^(0|[1-9][0-9]{0,19})$/.test(reply.revision)
        || BigInt(reply.revision) > 0xffffffffffffffffn
        || !Number.isSafeInteger(reply.pageCount) || reply.pageCount < 0 || reply.pageCount > 0xffffffff
        || typeof reply.full !== 'boolean' || !Array.isArray(reply.pages)) return null;
    if (reply.full) return reply.pages.length === 0 ? reply : null;
    if (!/^(0|[1-9][0-9]{0,19})$/.test(since) || BigInt(reply.revision) < BigInt(since)
        || (reply.revision === since && reply.pages.length)) return null;
    let last = -1;
    for (const page of reply.pages) {
      if (!Number.isInteger(page) || page <= last || page >= reply.pageCount) return null;
      last = page;
    }
    return reply;
  } catch {
    // A missing or incompatible binding must always use the full refresh path.
    return null;
  }
}
