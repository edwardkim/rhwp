// Run with gjs -m and the multi-page HWP fixture documented in README.md.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import {DocumentPreview} from '../sushi/rhwp/preview.mjs';

if (ARGV.length !== 1)
    throw new Error('Usage: gjs -m sushi-preview.mjs MULTIPAGE_HWP');

const file = Gio.File.new_for_commandline_arg(ARGV[0]);
let image;
let error;
const labels = [];
const view = new DocumentPreview(file, pixbuf => { image = pixbuf; }, (page, count, busy) => {
    if (!busy)
        labels.push([page, count]);
}, reason => { error = reason; });
const checksum = async page => {
    await view.load(page);
    if (error)
        throw error;
    if (view.page !== page || !image || Math.max(image.width, image.height) !== 1536)
        throw new Error('Incorrect page or resolution');
    return GLib.compute_checksum_for_bytes(GLib.ChecksumType.SHA256, image.read_pixel_bytes());
};
try {
    const first = await checksum(0);
    const second = await checksum(1);
    if (first === second || await checksum(0) !== first)
        throw new Error('The two fixture pages must be distinct and stable');
    if (labels.length !== 3 || labels.some(([, count]) => count !== view.count) || view.count < 2)
        throw new Error('Incorrect page count');
    const pending = view.load(1);
    view.close();
    await pending;
    if (labels.length !== 3 || error)
        throw new Error('A cancelled request notified the closed view');
} finally {
    view.close();
}
print(`Verified pages 1 → 2 → 1 of ${view.count} and cancellation`);
