using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;

namespace Rhwp.WinUI;

public sealed partial class MainWindow
{
    private const int MaxDeletePreviewCharacters = 64;

    private sealed class DeleteLine(PageSurface surface, PageFrame frame, ImageSource source, Rect rasterBounds,
        PageCaret anchor, Rect bounds, double[] caretStops, DocumentTarget target, double zoom)
    {
        public PageSurface Surface { get; } = surface;
        public PageFrame Frame { get; } = frame;
        public ImageSource Source { get; } = source;
        public Rect RasterBounds { get; } = rasterBounds;
        public PageCaret Anchor { get; } = anchor;
        public Rect Bounds { get; } = bounds;
        public double[] CaretStops { get; } = caretStops;
        public double Zoom { get; } = zoom;
        public DocumentTarget LatestTarget { get; set; } = target;
        public int Requested { get; set; }
    }

    private CancellationTokenSource? forwardDeleteRead;
    private (DocumentTarget Target, TextPosition Position, PageFrame Frame)? forwardDeleteProbe;
    private DeleteLine? forwardDeleteLine;
    private Canvas? forwardDeleteOverlay;
    private Image? forwardDeleteRaster;

    private void PrepareForwardDelete()
    {
        if (closing || !directEditing || directQueueRunning || HasActiveComposition ||
            directInputFont is not { LeftOrigin: true } ||
            page is not { } current || editorInfo?.Selection is not { } selection ||
            !SamePosition(selection.Anchor, selection.Focus) ||
            lastInputCaret is not { } position || position.Target != current.Target ||
            !pageSurfaces.TryGetValue(position.Caret.Page, out PageSurface? surface) ||
            surface.Frame is not { } frame || surface.RenderedBounds is not { } rasterBounds ||
            surface.Raster.Source is not { } source ||
            !surface.ContainsCommittedPoint(current.Target, new Point(position.Caret.X, position.Caret.Y)))
            return;

        if (forwardDeleteProbe is { } probe && probe.Target == current.Target &&
            SamePosition(probe.Position, selection.Focus) && ReferenceEquals(probe.Frame, frame))
            return;

        ResetForwardDelete();
        forwardDeleteProbe = (current.Target, selection.Focus, frame);
        var request = new CancellationTokenSource();
        forwardDeleteRead = request;
        _ = ReadForwardDeleteLineAsync(current, selection, position.Caret, surface, frame, source, rasterBounds, zoom, request);
    }

    private async Task ReadForwardDeleteLineAsync(PageInfo current, TextSelection selection, PageCaret anchor,
        PageSurface surface, PageFrame frame, ImageSource source, Rect rasterBounds, double renderZoom,
        CancellationTokenSource request)
    {
        using (request)
        {
            try
            {
                var token = request.Token;
                ImeEditContext context = await worker.ReadImeEditContextAsync(current.Target, token);
                ImeSurroundingText text = context.Context;
                if (text.TextTruncated || !SamePosition(context.Selection.Focus, selection.Focus) ||
                    !SamePosition(context.Selection.Anchor, selection.Anchor))
                    return;

                int utf16 = PageEditText.Utf16Offset(text.Text, text.CursorScalar);
                string suffix = text.Text[utf16..];
                // These are independent left-to-right scalar characters. Other graphemes
                // and paragraph joins always use the authoritative Native Delete display.
                if (suffix.Length is 0 or > MaxDeletePreviewCharacters ||
                    suffix.Any(c => c is not (>= ' ' and <= '~') and not (>= '\uac00' and <= '\ud7a3')))
                    return;

                var end = selection.Focus with { ScalarOffset = selection.Focus.ScalarOffset + (uint)suffix.Length };
                SelectionRectangle[] rectangles = await worker.GetSelectionRectanglesAsync(current,
                    new TextSelection(selection.Focus, end), token);
                if (rectangles is not [{ Page: var rowPage, Bounds: var row }] || rowPage != anchor.Page ||
                    row.X != anchor.X || row.Y != anchor.Y || row.Height != anchor.Height)
                    return;

                PageCaret?[] carets = await worker.GetFollowingCaretsAsync(current.Target, selection.Focus, suffix.Length, token);
                var stops = new double[carets.Length + 1];
                stops[0] = anchor.X;
                for (int i = 1; i < stops.Length; i++)
                {
                    PageCaret? caret = carets[i - 1];
                    if (caret is null || caret.Page != rowPage || caret.Y != anchor.Y ||
                        caret.Height != anchor.Height || caret.X <= stops[i - 1])
                        return;
                    stops[i] = caret.X;
                }
                // The selection rectangle can be rounded more coarsely than the end caret.
                row = row with { Width = Math.Max(row.Width, stops[^1] - anchor.X) };
                if (!token.IsCancellationRequested && ReferenceEquals(surface.Frame, frame) &&
                    page?.Target == current.Target && zoom == renderZoom &&
                    ReadWhiteSkiaStrip(frame, rasterBounds, row, anchor.CellBounds) is { } strip)
                    forwardDeleteLine = new DeleteLine(surface, frame, source, rasterBounds, anchor, strip, stops,
                        current.Target, renderZoom);
            }
            catch (OperationCanceledException) when (request.IsCancellationRequested || closing)
            {
            }
            catch (Exception error)
            {
                System.Diagnostics.Debug.WriteLine(error);
            }
            finally
            {
                if (ReferenceEquals(forwardDeleteRead, request))
                    forwardDeleteRead = null;
            }
        }
    }

    // The caret ascender need not contain all antialiasing. Find the first
    // blank scanline on each side, inside the cell or its adjoining line band.
    private static Rect? ReadWhiteSkiaStrip(PageFrame frame, Rect raster, CaretBounds row, CaretBounds? cell)
    {
        if (row.Width <= 0 || row.Height <= 0 || row.X < raster.X || row.Y < raster.Y ||
            row.X + row.Width > raster.Right || row.Y + row.Height > raster.Bottom)
            return null;
        double scale = frame.PixelWidth / raster.Width;
        int left = (int)Math.Floor((row.X - raster.X) * scale);
        int right = (int)Math.Ceiling((row.X + row.Width - raster.X) * scale);
        int top = (int)Math.Floor((row.Y - raster.Y) * scale);
        int bottom = (int)Math.Ceiling((row.Y + row.Height - raster.Y) * scale);
        if (right > frame.PixelWidth || bottom > frame.PixelHeight || left < 0 || top < 0)
            return null;

        int first = Math.Max(0, (int)Math.Ceiling(((cell?.Y ?? row.Y - row.Height) - raster.Y) * scale));
        double endY = cell is { } cellBounds ? cellBounds.Y + cellBounds.Height : row.Y + row.Height * 2;
        int last = Math.Min(frame.PixelHeight, (int)Math.Floor((endY - raster.Y) * scale));
        while (top > first && !WhiteScanline(top))
            top--;
        while (bottom < last && !WhiteScanline(bottom - 1))
            bottom++;

        for (int y = top; y < bottom; y++)
        {
            for (int x = left; x < right; x++)
            {
                int offset = (y * frame.PixelWidth + x) * 4;
                byte value = frame.Bgra[offset];
                if (frame.Bgra[offset + 1] != value || frame.Bgra[offset + 2] != value ||
                    frame.Bgra[offset + 3] != 255 ||
                    (value != 255 && (y == top || y == bottom - 1 || x == left || x == right - 1)))
                    return null;
            }
        }
        return new Rect(raster.X + left / scale, raster.Y + top / scale, (right - left) / scale, (bottom - top) / scale);

        bool WhiteScanline(int y)
        {
            for (int x = left; x < right; x++)
            {
                int i = (y * frame.PixelWidth + x) * 4;
                if (frame.Bgra[i] != 255 || frame.Bgra[i + 1] != 255 ||
                    frame.Bgra[i + 2] != 255 || frame.Bgra[i + 3] != 255)
                    return false;
            }
            return true;
        }
    }

    private void QueueForwardDelete()
    {
        if (!CanQueueDirectEdit)
            return;
        EmptyInputControl(preserveForwardDelete: true);
        forwardDeleteRead?.Cancel();
        DeleteLine? preview = forwardDeleteLine;
        if (preview is not null && !ReferenceEquals(preview.Surface.Frame, preview.Frame))
        {
            ResetForwardDelete();
            preview = null;
        }
        bool shiftsGlyphs = preview is not null && preview.Requested + 1 < preview.CaretStops.Length;
        if (shiftsGlyphs && preview is not null)
        {
            preview.Requested++;
            DrawForwardDelete(preview);
        }

        renderRequest?.Cancel();
        EnqueueDirectEdit(async () =>
        {
            if (preview is not null && ReferenceEquals(forwardDeleteLine, preview) &&
                preview.LatestTarget != page?.Target)
                ResetForwardDelete();
            bool succeeded = false;
            try
            {
                await ApplyDirectKeyAsync(NativeEditKey.DeleteForward, extendSelection: false);
                succeeded = true;
            }
            finally
            {
                if (preview is not null && ReferenceEquals(forwardDeleteLine, preview))
                {
                    ulong expectedRevision = preview.LatestTarget.Revision + (shiftsGlyphs ? 1UL : 0UL);
                    if (succeeded && page is { } current && current.Target.Revision == expectedRevision &&
                        lastInputCaret is { } position && position.Target == current.Target &&
                        position.Caret.Page == preview.Anchor.Page && position.Caret.X == preview.Anchor.X &&
                        position.Caret.Y == preview.Anchor.Y && position.Caret.Height == preview.Anchor.Height)
                        preview.LatestTarget = current.Target;
                    else
                    {
                        ResetForwardDelete();
                        DrawCompositionFeedback();
                    }
                }
            }
        });
    }

    private bool DrawForwardDelete(DeleteLine preview)
    {
        if (preview.Zoom != zoom || !pageSurfaces.TryGetValue(preview.Anchor.Page, out PageSurface? surface) ||
            !ReferenceEquals(surface, preview.Surface) ||
            continuousPages?.TryGet(preview.Anchor.Page, out PagePlacement placement) != true)
            return false;
        if (forwardDeleteOverlay is null)
        {
            forwardDeleteRaster = new Image { Stretch = Stretch.Fill, Clip = new RectangleGeometry() };
            forwardDeleteOverlay = new Canvas
            {
                Background = (Brush)PageLayers.Resources["PagePaperBrush"],
                Clip = new RectangleGeometry(), IsHitTestVisible = false,
                Children = { forwardDeleteRaster },
            };
        }
        if (!preview.Surface.Layer.Children.Contains(forwardDeleteOverlay))
            preview.Surface.Layer.Children.Add(forwardDeleteOverlay);

        Rect bounds = preview.Bounds;
        Rect raster = preview.RasterBounds;
        double start = preview.CaretStops[preview.Requested];
        double advance = start - preview.CaretStops[0];
        Canvas.SetLeft(forwardDeleteOverlay, bounds.X * zoom);
        Canvas.SetTop(forwardDeleteOverlay, bounds.Y * zoom);
        forwardDeleteOverlay.Width = bounds.Width * zoom;
        forwardDeleteOverlay.Height = bounds.Height * zoom;
        ((RectangleGeometry)forwardDeleteOverlay.Clip).Rect = new Rect(0, 0,
            forwardDeleteOverlay.Width, forwardDeleteOverlay.Height);

        Image image = forwardDeleteRaster!;
        image.Source = preview.Source;
        image.Width = raster.Width * zoom;
        image.Height = raster.Height * zoom;
        Canvas.SetLeft(image, (raster.X - bounds.X - advance) * zoom);
        Canvas.SetTop(image, (raster.Y - bounds.Y) * zoom);
        ((RectangleGeometry)image.Clip).Rect = new Rect((start - raster.X) * zoom,
            (bounds.Y - raster.Y) * zoom, Math.Max(0, bounds.Right - start) * zoom, bounds.Height * zoom);
        ShowDirectCaret((placement.Left + preview.Anchor.X) * zoom, (placement.Top + preview.Anchor.Y) * zoom,
            preview.Anchor.Height * zoom);
        return true;
    }

    private void ResetForwardDelete()
    {
        forwardDeleteRead?.Cancel();
        forwardDeleteProbe = null;
        if (forwardDeleteOverlay is not null && forwardDeleteLine is { } line)
            line.Surface.Layer.Children.Remove(forwardDeleteOverlay);
        if (forwardDeleteRaster is not null)
            forwardDeleteRaster.Source = null;
        forwardDeleteLine = null;
    }
}
