import { t as uiText } from '../i18n/index.ts';
import { ModalDialog } from './dialog';
import type { LinkDestination } from '../core/link-navigation';

class LinkDestinationDialog extends ModalDialog {
  constructor(private readonly target: LinkDestination) { super(uiText('ui.link.destination.dialog.x1f233e148'), 500); }
  protected createBody(): HTMLElement {
    const body = document.createElement('div');
    const help = document.createElement('p');
    help.textContent = this.target.kind === 'registeredApplication'
      ? uiText('ui.link.destination.dialog.x6e6c72f72')
      : uiText('ui.link.destination.dialog.x79b8653b4');
    const uri = document.createElement('textarea'); uri.readOnly = true; uri.value = this.target.uri; uri.rows = 3;
    uri.style.width = '100%'; uri.setAttribute('aria-label', uiText('ui.link.destination.dialog.x6293e749c'));
    const copy = document.createElement('button'); copy.textContent = uiText('ui.link.destination.dialog.x225e16057'); copy.className = 'dialog-btn';
    copy.onclick = () => { void navigator.clipboard.writeText(this.target.uri).catch(() => { uri.focus(); uri.select(); }); };
    body.append(help, uri, copy); return body;
  }
  protected onConfirm(): boolean {
    if (this.target.kind === 'registeredApplication') window.location.assign(this.target.uri);
    else document.getElementById('file-input')?.click();
    return true;
  }
  override show(): void {
    super.show(); this.dialog.classList.add('dialog-link-destination');
    this.dialog.querySelector('.dialog-btn-primary')!.textContent = this.target.kind === 'registeredApplication' ? uiText('ui.link.destination.dialog.xa19a668f7') : uiText('ui.link.destination.dialog.xa3d68212d');
  }
}
export function showLinkDestinationDialog(target: LinkDestination): void { new LinkDestinationDialog(target).show(); }
