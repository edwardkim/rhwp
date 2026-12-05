// GNOME Sushi 43–50 (GTK 3).
const {Gdk, Gio, GLib, GObject, Gtk} = imports.gi;
const {Renderer} = imports.ui.renderer;

var mimeTypes = ['application/x-hwp', 'application/hwp+zip'];

var Klass = GObject.registerClass({
    Implements: [Renderer],
    Properties: {
        fullscreen: GObject.ParamSpec.boolean('fullscreen', '', '', GObject.ParamFlags.READABLE, false),
        ready: GObject.ParamSpec.boolean('ready', '', '', GObject.ParamFlags.READABLE, false),
    },
}, class RhwpDocumentView extends Gtk.Box {
    _init(file) {
        super._init({orientation: Gtk.Orientation.VERTICAL});
        this.area = new Gtk.DrawingArea({hexpand: true, vexpand: true});
        this.pack_start(this.area, true, true, 0);
        this.area.connect('draw', (area, cr) => {
            if (this.image) {
                const width = area.get_allocated_width(), height = area.get_allocated_height();
                const scale = Math.min(width / this.image.width, height / this.image.height);
                cr.translate((width - scale * this.image.width) / 2, (height - scale * this.image.height) / 2);
                cr.scale(scale, scale);
                Gdk.cairo_set_source_pixbuf(cr, this.image, 0, 0);
                cr.paint();
            }
            return false;
        });
        const bar = new Gtk.Box({halign: Gtk.Align.CENTER, spacing: 8});
        this.label = new Gtk.Label();
        const button = (icon, name, delta) => {
            const btn = Gtk.Button.new_from_icon_name(icon, Gtk.IconSize.BUTTON);
            btn.set_tooltip_text(name);
            btn.get_accessible().set_name(name);
            btn.set_sensitive(false);
            btn.connect('clicked', () => this.preview?.load(this.preview.page + delta));
            return btn;
        };
        this.prev = button('go-previous-symbolic', '이전 쪽', -1);
        this.next = button('go-next-symbolic', '다음 쪽', 1);
        for (const child of [this.prev, this.label, this.next])
            bar.add(child);
        this.pack_end(bar, false, false, 4);
        this.connect('destroy', () => {
            this.closed = true;
            this.preview?.close();
            this.preview = this.image = null;
        });
        const module = Gio.File.new_for_path(GLib.build_filenamev([
            GLib.get_user_data_dir(), 'sushi', 'rhwp', 'preview.mjs',
        ]));
        import(module.get_uri()).then(({DocumentPreview}) => {
            if (this.closed)
                return;
            this.preview = new DocumentPreview(file, image => {
                this.image = image;
                this.area.queue_draw();
                if (!this.ready)
                    this.isReady();
            }, (page, count, busy) => {
                this.label.set_text(count ? `${page + 1} / ${count}` : '');
                this.prev.set_sensitive(!busy && page > 0);
                this.next.set_sensitive(!busy && page + 1 < count);
            }, error => this.report(error));
            this.preview.load(0);
        }).catch(error => this.report(error));
    }

    report(error) {
        if (!this.closed)
            this.emit('error', new GLib.Error(Gio.io_error_quark(), Gio.IOErrorEnum.FAILED, error.message));
    }

    get moveOnClick() { return false; }
    get ready() { return !!this._ready; }
    get fullscreen() { return !!this._fullscreen; }
});
