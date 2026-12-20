// GNOME Sushi's GTK 4 plugin API v1.
import Gtk from 'gi://Gtk?version=4.0';
import Gdk from 'gi://Gdk?version=4.0';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import {Renderer} from 'resource://org/gnome/NautilusPreviewer/plugin-api-1.js';
import {DocumentPreview} from '../rhwp/preview.mjs';

export const contentTypes = ['application/x-hwp', 'application/hwp+zip'];

export const Klass = GObject.registerClass({Implements: [Renderer]},
    class RhwpDocumentView extends Gtk.Box {
        constructor(file, _info, properties = {}) {
            super({...properties, orientation: Gtk.Orientation.VERTICAL});
            const picture = new Gtk.Picture({hexpand: true, vexpand: true, can_shrink: true});
            this.append(picture);
            const bar = new Gtk.Box({halign: Gtk.Align.CENTER, spacing: 8, margin_bottom: 4});
            const label = new Gtk.Label();
            const button = (icon, name, delta) => {
                const btn = new Gtk.Button({icon_name: icon, tooltip_text: name, sensitive: false});
                btn.update_property([Gtk.AccessibleProperty.LABEL], [name]);
                btn.connect('clicked', () => this.preview?.load(this.preview.page + delta));
                return btn;
            };
            const prev = button('go-previous-symbolic', '이전 쪽', -1);
            const next = button('go-next-symbolic', '다음 쪽', 1);
            for (const child of [prev, label, next])
                bar.append(child);
            this.append(bar);
            this.markInitialized();
            const fail = error => this.markFailed(
                new GLib.Error(Gio.io_error_quark(), Gio.IOErrorEnum.FAILED, error.message));
            try {
                this.preview = new DocumentPreview(file, image => {
                    picture.set_paintable(Gdk.Texture.new_for_pixbuf(image));
                    this.markReady();
                }, (page, count, busy) => {
                    label.set_label(count ? `${page + 1} / ${count}` : '');
                    prev.set_sensitive(!busy && page > 0);
                    next.set_sensitive(!busy && page + 1 < count);
                }, fail);
                this.preview.load(0);
            } catch (error) {
                // The host connects its failed handler after constructing the renderer.
                Promise.resolve().then(() => { if (!this.cancellable.is_cancelled()) fail(error); });
            }
        }

        stop() { this.preview?.close(); }
        cleanup() { this.stop(); this.preview = null; }
    });
