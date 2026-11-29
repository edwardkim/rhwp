using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;

namespace Rhwp.WinUI;

public sealed partial class MainWindow
{
    private const int MaxEditPreviewCharacters = 64;

    private sealed class EditLine(PageSurface surface, PageFrame frame, ImageSource source, Rect rasterBounds,
        PageCaret anchor, Rect bounds, double[] caretStops, double freeWidth, bool canDelete,
        DocumentTarget target, double zoom)
    {
        public PageSurface Surface { get; } = surface;
        public PageFrame Frame { get; } = frame;
        public ImageSource Source { get; } = source;
        public Rect RasterBounds { get; } = rasterBounds;
        public PageCaret Anchor { get; } = anchor;
        public Rect Bounds { get; } = bounds;
        public double[] CaretStops { get; } = caretStops;
        public double FreeWidth { get; } = freeWidth;
        public bool CanDelete { get; } = canDelete;
        public double Zoom { get; } = zoom;
        public DocumentTarget LatestTarget { get; set; } = target;
        public int Requested { get; set; }
    }

    private CancellationTokenSource? forwardDeleteRead;
    private (DocumentTarget Target, TextPosition Position, PageFrame Frame)? forwardDeleteProbe;
    private bool editLineAtEnd;
    private EditLine? editLine;
    private Canvas? forwardDeleteOverlay;
    private Image? forwardDeleteRaster;

    private void PrepareDirectEditLine()
    {
        if (closing || !directEditing || directQueueRunning || directInputFont is null ||
            editorInfo?.CompositionId is not null ||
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
        _ = ReadDirectEditLineAsync(current, selection, position.Caret, surface, frame, source, rasterBounds, zoom, request);
    }

    private async Task ReadDirectEditLineAsync(PageInfo current, TextSelection selection, PageCaret anchor,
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
                if (suffix.Length == 0)
                {
                    if (OwnsEditLine())
                        editLineAtEnd = true;
                    return;
                }
                // These are independent left-to-right scalar characters. Other graphemes
                // and paragraph joins always use the authoritative Native Delete display.
                if (directInputFont is not { LeftOrigin: true } || suffix.Length > MaxEditPreviewCharacters ||
                    suffix.Any(c => c is not (>= ' ' and <= '~') and not (>= '\uac00' and <= '\ud7a3')))
                    return;

                var end = selection.Focus with { ScalarOffset = selection.Focus.ScalarOffset + (uint)suffix.Length };
                SelectionRectangle[] rectangles = await worker.GetSelectionRectanglesAsync(current,
                    new TextSelection(selection.Focus, end), token);
                if (rectangles is not [{ Page: var rowPage, Bounds: var row }] || rowPage != anchor.Page ||
                    row.X != anchor.X || !OverlapsRow(anchor))
                    return;

                PageCaret?[] carets = await worker.GetFollowingCaretsAsync(current.Target, selection.Focus, suffix.Length, token);
                var stops = new double[carets.Length + 1];
                stops[0] = anchor.X;
                bool canDelete = row.Y == anchor.Y && row.Height == anchor.Height;
                double top = Math.Min(row.Y, anchor.Y);
                double bottom = Math.Max(row.Y + row.Height, anchor.Y + anchor.Height);
                for (int i = 1; i < stops.Length; i++)
                {
                    PageCaret? caret = carets[i - 1];
                    if (caret is null || caret.Page != rowPage || !OverlapsRow(caret) || caret.X <= stops[i - 1])
                        return;
                    stops[i] = caret.X;
                    canDelete &= caret.Y == anchor.Y && caret.Height == anchor.Height;
                    top = Math.Min(top, caret.Y);
                    bottom = Math.Max(bottom, caret.Y + caret.Height);
                }
                // The selection rectangle can be rounded more coarsely than the end caret.
                CaretBounds stripBounds = row with
                {
                    Y = top,
                    Width = Math.Max(row.Width, stops[^1] - anchor.X),
                    Height = bottom - top,
                };
                if (OwnsEditLine() &&
                    ReadWhiteSkiaStrip(frame, rasterBounds, stripBounds, anchor.CellBounds, out bool blankSides) is { } strip)
                {
                    double right = anchor.CellBounds is { } cell ? cell.X + cell.Width : current.Width;
                    double freeWidth = WhiteSpaceRightOfStrip(frame, rasterBounds, strip, right);
                    editLine = new EditLine(surface, frame, source, rasterBounds, anchor, strip, stops,
                        freeWidth, canDelete && blankSides, current.Target, renderZoom);
                }

                bool OverlapsRow(PageCaret caret) => caret.Y < row.Y + row.Height && row.Y < caret.Y + caret.Height;

                bool OwnsEditLine() => !token.IsCancellationRequested && ReferenceEquals(forwardDeleteRead, request) &&
                    ReferenceEquals(surface.Frame, frame) && page?.Target == current.Target && zoom == renderZoom;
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
                {
                    forwardDeleteRead = null;
                    if (compositionFeedback is not null)
                        PostCompositionFeedback();
                }
            }
        }
    }

    private static double WhiteSpaceRightOfStrip(PageFrame frame, Rect raster, Rect strip, double rightBound)
    {
        double scale = frame.PixelWidth / raster.Width;
        int start = (int)Math.Round((strip.Right - raster.X) * scale);
        int top = (int)Math.Round((strip.Y - raster.Y) * scale);
        int bottom = (int)Math.Round((strip.Bottom - raster.Y) * scale);
        int limit = Math.Min(frame.PixelWidth, (int)Math.Floor((rightBound - raster.X) * scale));
        for (int x = start; x < limit; x++)
        {
            for (int y = top; y < bottom; y++)
            {
                int i = (y * frame.PixelWidth + x) * 4;
                if (frame.Bgra[i] != 255 || frame.Bgra[i + 1] != 255 ||
                    frame.Bgra[i + 2] != 255 || frame.Bgra[i + 3] != 255)
                    return (x - start) / scale;
            }
        }
        return Math.Max(0, limit - start) / scale;
    }

    // The caret ascender need not contain all antialiasing. Find the first
    // blank scanline on each side, inside the cell or its adjoining line band.
    private static Rect? ReadWhiteSkiaStrip(PageFrame frame, Rect raster, CaretBounds row, CaretBounds? cell,
        out bool blankSides)
    {
        blankSides = true;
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
                    frame.Bgra[offset + 3] != 255 || (value != 255 && (y == top || y == bottom - 1)))
                    return null;
                if (value != 255 && (x == left || x == right - 1))
                    blankSides = false;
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
        EditLine? preview = editLine;
        if (preview is not null && !ReferenceEquals(preview.Surface.Frame, preview.Frame))
        {
            ResetForwardDelete();
            preview = null;
        }
        bool shiftsGlyphs = preview is { CanDelete: true } && preview.Requested + 1 < preview.CaretStops.Length;
        if (shiftsGlyphs && preview is not null)
        {
            preview.Requested++;
            DrawForwardDelete(preview);
        }

        renderRequest?.Cancel();
        EnqueueDirectEdit(async () =>
        {
            if (preview is not null && ReferenceEquals(editLine, preview) &&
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
                if (preview is not null && ReferenceEquals(editLine, preview))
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

    private bool DrawForwardDelete(EditLine preview)
    {
        double start = preview.CaretStops[preview.Requested];
        double advance = start - preview.CaretStops[0];
        if (continuousPages?.TryGet(preview.Anchor.Page, out PagePlacement placement) != true ||
            !DrawShiftedEditLine(preview, start, -advance, preview.Bounds.Width))
            return false;
        ShowDirectCaret((placement.Left + preview.Anchor.X) * zoom, (placement.Top + preview.Anchor.Y) * zoom,
            preview.Anchor.Height * zoom);
        return true;
    }

    private bool DrawShiftedEditLine(EditLine preview, double sourceStart, double shift, double width)
    {
        if (preview.Zoom != zoom || !pageSurfaces.TryGetValue(preview.Anchor.Page, out PageSurface? surface) ||
            !ReferenceEquals(surface, preview.Surface) || !ReferenceEquals(surface.Frame, preview.Frame))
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
        double paintStart = shift > 0 ? sourceStart : bounds.X;
        forwardDeleteOverlay.Visibility = Visibility.Visible;
        Canvas.SetLeft(forwardDeleteOverlay, paintStart * zoom);
        Canvas.SetTop(forwardDeleteOverlay, bounds.Y * zoom);
        forwardDeleteOverlay.Width = width * zoom;
        forwardDeleteOverlay.Height = bounds.Height * zoom;
        ((RectangleGeometry)forwardDeleteOverlay.Clip).Rect = new Rect(0, 0,
            forwardDeleteOverlay.Width, forwardDeleteOverlay.Height);

        Image image = forwardDeleteRaster!;
        image.Source = preview.Source;
        image.Width = raster.Width * zoom;
        image.Height = raster.Height * zoom;
        Canvas.SetLeft(image, (raster.X - paintStart + shift) * zoom);
        Canvas.SetTop(image, (raster.Y - bounds.Y) * zoom);
        ((RectangleGeometry)image.Clip).Rect = new Rect((sourceStart - raster.X) * zoom,
            (bounds.Y - raster.Y) * zoom, Math.Max(0, bounds.Right - sourceStart) * zoom, bounds.Height * zoom);
        return true;
    }

    private void ResetForwardDelete(bool keepPreparedLine = false)
    {
        if (keepPreparedLine && editLine is not { Requested: > 0 })
            return;
        forwardDeleteRead?.Cancel();
        forwardDeleteProbe = null;
        editLineAtEnd = false;
        if (forwardDeleteOverlay is not null && editLine is { } line)
            line.Surface.Layer.Children.Remove(forwardDeleteOverlay);
        if (forwardDeleteRaster is not null)
            forwardDeleteRaster.Source = null;
        editLine = null;
    }
}
