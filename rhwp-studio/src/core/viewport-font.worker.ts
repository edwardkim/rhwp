import { selectCollectionFont } from './sfnt-names';

const scope = self as unknown as {
  onmessage: ((event: MessageEvent<{ bytes: ArrayBuffer; postscriptNames: string[] }>) => void) | null;
  postMessage(bytes: (ArrayBuffer | null)[], transfer: Transferable[]): void;
};

scope.onmessage = ({ data }) => {
  const selected = data.postscriptNames.map(name => selectCollectionFont(data.bytes, name)?.bytes ?? null);
  scope.postMessage(selected, selected.filter((bytes): bytes is ArrayBuffer => bytes !== null));
};
