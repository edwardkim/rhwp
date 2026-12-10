import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GdkPixbuf from 'gi://GdkPixbuf';

// The helper reads its GFile once and keeps the document open between pages.
// Only one request may be in flight. Each frame is bounded to a 1536px PNG.
export class DocumentPreview {
    constructor(file, show, update, failed) {
        this.show = show;
        this.update = update;
        this.failed = failed;
        this.page = 0;
        this.count = 0;
        this.busy = false;
        this.cancel = new Gio.Cancellable();
        this.child = Gio.Subprocess.new(['rhwp-gtk', '--preview-pages', file.get_uri()],
            Gio.SubprocessFlags.STDIN_PIPE | Gio.SubprocessFlags.STDOUT_PIPE);
        this.input = this.child.get_stdout_pipe();
        this.output = this.child.get_stdin_pipe();
    }

    close() {
        if (this.cancel.is_cancelled())
            return;
        this.cancel.cancel();
        this.child.force_exit();
        this.show = this.update = this.failed = null;
    }

    async read(length) {
        const output = new Uint8Array(length);
        for (let offset = 0; offset < length;) {
            const bytes = await new Promise((resolve, reject) => {
                this.input.read_bytes_async(length - offset, GLib.PRIORITY_DEFAULT, this.cancel, (stream, result) => {
                    try { resolve(stream.read_bytes_finish(result)); } catch (error) { reject(error); }
                });
            });
            if (!bytes.get_size())
                throw new Error('문서 미리보기를 읽을 수 없습니다.');
            const chunk = bytes.get_data();
            output.set(chunk, offset);
            offset += chunk.length;
        }
        return output;
    }

    async load(page) {
        if (this.cancel.is_cancelled() || this.busy || page < 0 || (this.count && page >= this.count))
            return;
        this.busy = true;
        this.update(this.page, this.count, true);
        try {
            const request = new Uint8Array(4);
            new DataView(request.buffer).setUint32(0, page);
            await new Promise((resolve, reject) => {
                this.output.write_bytes_async(GLib.Bytes.new(request), GLib.PRIORITY_DEFAULT, this.cancel,
                    (stream, result) => {
                        try {
                            if (stream.write_bytes_finish(result) !== request.length)
                                throw new Error('미리보기 쪽을 요청할 수 없습니다.');
                            resolve();
                        } catch (error) { reject(error); }
                    });
            });
            const header = new DataView((await this.read(8)).buffer);
            const count = header.getUint32(0);
            const size = header.getUint32(4);
            if (page >= count || (this.count && this.count !== count) || !size || size > 16 * 1024 * 1024)
                throw new Error('올바르지 않은 미리보기 응답입니다.');
            const stream = Gio.MemoryInputStream.new_from_bytes(GLib.Bytes.new(await this.read(size)));
            const image = await new Promise((resolve, reject) => {
                GdkPixbuf.Pixbuf.new_from_stream_async(stream, this.cancel, (_source, result) => {
                    try { resolve(GdkPixbuf.Pixbuf.new_from_stream_finish(result)); } catch (error) { reject(error); }
                });
            });
            if (!this.cancel.is_cancelled()) {
                this.page = page;
                this.count = count;
                this.show(image);
                this.update(page, count, false);
            }
        } catch (error) {
            if (!this.cancel.is_cancelled()) {
                const report = this.failed;
                this.close();
                report(error);
            }
        } finally {
            this.busy = false;
        }
    }
}
