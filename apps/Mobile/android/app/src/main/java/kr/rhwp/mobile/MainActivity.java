package kr.rhwp.mobile;

import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.os.CancellationSignal;
import android.os.ParcelFileDescriptor;
import android.print.PageRange;
import android.print.PrintAttributes;
import android.print.PrintDocumentAdapter;
import android.print.PrintDocumentInfo;
import android.print.PrintManager;
import android.provider.DocumentsContract;
import android.provider.OpenableColumns;
import io.flutter.embedding.android.FlutterActivity;
import io.flutter.embedding.engine.FlutterEngine;
import io.flutter.plugin.common.MethodCall;
import io.flutter.plugin.common.MethodChannel;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.RejectedExecutionException;

public final class MainActivity extends FlutterActivity {
    private static final int OPEN_DOCUMENT = 0x5248;
    private static final int EXPORT_DOCUMENT = 0x5249;
    private static final int OPEN_IMAGE = 0x524a;
    private static final int MAX_IMPORT_BYTES = 16 * 1024 * 1024;
    private static final int MAX_PDF_BYTES = 32 * 1024 * 1024;
    // Android parcels text as UTF-16. Leave room below Binder's shared buffer limit.
    private static final int MAX_CLIPBOARD_CHARACTERS = 256 * 1024;
    private final ExecutorService documentIo = Executors.newSingleThreadExecutor();
    private MethodChannel documents;
    private Selection pending;
    private Uri incomingDocument;
    private boolean preparingPrint;

    private static final class Selection {
        final int code;
        final File source;
        final MethodChannel.Result result;

        Selection(int code, File source, MethodChannel.Result result) {
            this.code = code;
            this.source = source;
            this.result = result;
        }
    }

    @Override
    public void configureFlutterEngine(FlutterEngine engine) {
        super.configureFlutterEngine(engine);
        receiveDocument(getIntent());
        documents = new MethodChannel(engine.getDartExecutor().getBinaryMessenger(), "kr.rhwp.mobile/documents");
        documents.setMethodCallHandler(this::handleDocumentMethod);
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        receiveDocument(intent);
    }

    private void receiveDocument(Intent intent) {
        Uri uri = intent == null ? null : intent.getData();
        if (uri != null && Intent.ACTION_VIEW.equals(intent.getAction()) && "content".equals(uri.getScheme())) {
            incomingDocument = uri;
            notifyIncomingDocument();
        }
    }

    private void notifyIncomingDocument() {
        if (documents != null && incomingDocument != null && pending == null && !preparingPrint) {
            documents.invokeMethod("documentAvailable", null);
        }
    }

    private void handleDocumentMethod(MethodCall call, MethodChannel.Result result) {
        try {
            switch (call.method) {
                case "appVersion":
                    android.content.pm.PackageInfo info = getPackageManager().getPackageInfo(getPackageName(), 0);
                    long build = android.os.Build.VERSION.SDK_INT >= 28 ? info.getLongVersionCode() : info.versionCode;
                    Map<String, String> version = new HashMap<>();
                    version.put("version", info.versionName);
                    version.put("build", Long.toString(build));
                    result.success(version);
                    break;
                case "dataDirectory":
                    result.success(dataDirectory().getAbsolutePath());
                    break;
                case "openDocument":
                    choose(new Intent(Intent.ACTION_OPEN_DOCUMENT)
                            .addCategory(Intent.CATEGORY_OPENABLE)
                            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                            .setType("*/*"), new Selection(OPEN_DOCUMENT, null, result));
                    break;
                case "openImage":
                    choose(new Intent(Intent.ACTION_OPEN_DOCUMENT)
                            .addCategory(Intent.CATEGORY_OPENABLE)
                            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                            .setType("image/*")
                            .putExtra(Intent.EXTRA_MIME_TYPES, new String[] {"image/png", "image/jpeg"}),
                            new Selection(OPEN_IMAGE, null, result));
                    break;
                case "takePendingDocument":
                    takePendingDocument(result);
                    break;
                case "exportDocument":
                    String name = call.argument("name");
                    File source = exportSource(call.argument("path"));
                    choose(new Intent(Intent.ACTION_CREATE_DOCUMENT)
                            .addCategory(Intent.CATEGORY_OPENABLE)
                            .addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
                            .setType(exportMimeType(name))
                            .putExtra(Intent.EXTRA_TITLE, name), new Selection(EXPORT_DOCUMENT, source, result));
                    break;
                case "printPdf":
                    printPdf(call, result);
                    break;
                case "setClipboard":
                    setClipboard(call.argument("plain"), call.argument("html"));
                    result.success(null);
                    break;
                case "getClipboard":
                    result.success(getClipboard());
                    break;
                default:
                    result.notImplemented();
            }
        } catch (IOException | android.content.pm.PackageManager.NameNotFoundException | RuntimeException error) {
            result.error("document", error.getLocalizedMessage(), null);
        }
    }

    private void setClipboard(String plain, String html) throws IOException {
        ClipboardManager clipboard = getSystemService(ClipboardManager.class);
        if (clipboard == null || plain == null || plain.length() > MAX_CLIPBOARD_CHARACTERS) {
            throw new IOException("선택한 내용을 클립보드에 복사할 수 없습니다.");
        }
        ClipData clip = html != null && html.length() <= MAX_CLIPBOARD_CHARACTERS - plain.length()
                ? ClipData.newHtmlText("RHWP", plain, html)
                : ClipData.newPlainText("RHWP", plain);
        clipboard.setPrimaryClip(clip);
    }

    private Map<String, String> getClipboard() {
        ClipboardManager clipboard = getSystemService(ClipboardManager.class);
        ClipData clip = clipboard == null ? null : clipboard.getPrimaryClip();
        if (clip == null || clip.getItemCount() == 0) return null;
        ClipData.Item item = clip.getItemAt(0);
        CharSequence plain = item.getText();
        if (plain == null) return null;
        Map<String, String> payload = new HashMap<>();
        payload.put("plain", plain.toString());
        if (item.getHtmlText() != null) payload.put("html", item.getHtmlText());
        return payload;
    }

    private void takePendingDocument(MethodChannel.Result result) {
        if (pending != null || preparingPrint || incomingDocument == null) {
            result.success(null);
            return;
        }
        Uri uri = incomingDocument;
        incomingDocument = null;
        pending = new Selection(OPEN_DOCUMENT, null, result);
        processSelection(pending, uri);
    }

    @SuppressWarnings("deprecation")
    private void choose(Intent intent, Selection selection) throws IOException {
        if (pending != null || preparingPrint) {
            throw new IOException("다른 파일 작업이 진행 중입니다.");
        }
        pending = selection;
        try {
            startActivityForResult(intent, selection.code);
        } catch (RuntimeException error) {
            pending = null;
            throw error;
        }
    }

    @Override
    @SuppressWarnings("deprecation")
    protected void onActivityResult(int code, int resultCode, Intent data) {
        super.onActivityResult(code, resultCode, data);
        Selection selection = pending;
        if (selection == null || selection.code != code) return;
        if (resultCode != RESULT_OK) {
            complete(selection, code == EXPORT_DOCUMENT ? Boolean.FALSE : null, null);
            return;
        }
        Uri uri = data == null ? null : data.getData();
        if (uri == null) {
            complete(selection, null, new IOException("선택한 문서의 경로를 찾을 수 없습니다."));
            return;
        }
        processSelection(selection, uri);
    }

    private void processSelection(Selection selection, Uri uri) {
        documentIo.execute(() -> {
            try {
                Object value;
                if (selection.code == EXPORT_DOCUMENT) {
                    writeExport(selection.source, uri);
                    value = Boolean.TRUE;
                } else {
                    value = importFile(uri, selection.code == OPEN_IMAGE);
                }
                runOnUiThread(() -> complete(selection, value, null));
            } catch (IOException | RuntimeException error) {
                runOnUiThread(() -> complete(selection, null, error));
            }
        });
    }

    private void complete(Selection selection, Object value, Exception error) {
        if (pending != selection) return;
        pending = null;
        if (error == null) {
            selection.result.success(value);
        } else {
            selection.result.error("document", error.getLocalizedMessage(), null);
        }
        notifyIncomingDocument();
    }

    private Map<String, String> importFile(Uri uri, boolean image) throws IOException {
        String name = getDisplayName(uri);
        String format = extension(name);
        if (image) {
            if (!format.equals("png") && !format.equals("jpg") && !format.equals("jpeg")) {
                throw new IOException("PNG 또는 JPEG 그림을 선택하세요.");
            }
        } else if (!format.equals("hwp") && !format.equals("hwpx")) {
            throw new IOException("HWP 또는 HWPX 문서를 선택하세요.");
        }
        File staged = File.createTempFile("rhwp-import-", "." + format, getCacheDir());
        try (InputStream input = getContentResolver().openInputStream(uri);
             OutputStream output = new FileOutputStream(staged)) {
            copy(input, output, MAX_IMPORT_BYTES);
        } catch (IOException | RuntimeException error) {
            staged.delete();
            throw error;
        }
        Map<String, String> document = new HashMap<>();
        document.put("path", staged.getAbsolutePath());
        document.put("name", name);
        return document;
    }

    private String getDisplayName(Uri uri) throws IOException {
        try (Cursor cursor = getContentResolver().query(uri,
                new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst() && cursor.getString(0) != null) {
                return cursor.getString(0);
            }
        }
        throw new IOException("선택한 파일 이름을 읽을 수 없습니다.");
    }

    private void writeExport(File source, Uri destination) throws IOException {
        try (InputStream input = new FileInputStream(source);
             OutputStream output = getContentResolver().openOutputStream(destination, "w")) {
            copy(input, output, Long.MAX_VALUE);
        } catch (IOException | RuntimeException error) {
            // ACTION_CREATE_DOCUMENT created this output for the current export.
            try {
                DocumentsContract.deleteDocument(getContentResolver(), destination);
            } catch (Exception cleanupError) {
                error.addSuppressed(cleanupError);
            }
            throw error;
        }
    }

    private void printPdf(MethodCall call, MethodChannel.Result result) throws IOException {
        if (pending != null || preparingPrint) throw new IOException("다른 파일 작업이 진행 중입니다.");
        String name = call.argument("name");
        Integer pageCount = call.argument("pageCount");
        if (!"application/pdf".equals(exportMimeType(name)) || pageCount == null || pageCount < 1) {
            throw new IOException("인쇄할 PDF와 쪽 수가 필요합니다.");
        }
        File source = exportSource(call.argument("path"));
        PrintManager manager = getSystemService(PrintManager.class);
        if (manager == null) throw new IOException("기기의 인쇄 서비스를 사용할 수 없습니다.");
        preparingPrint = true;
        documentIo.execute(() -> {
            File staged = null;
            try {
                staged = File.createTempFile("rhwp-print-", ".pdf", getCacheDir());
                try (InputStream input = new FileInputStream(source);
                     OutputStream output = new FileOutputStream(staged)) {
                    copy(input, output, MAX_PDF_BYTES);
                }
                File printable = staged;
                runOnUiThread(() -> {
                    preparingPrint = false;
                    if (isDestroyed() || isFinishing()) {
                        printable.delete();
                        result.success(false);
                        return;
                    }
                    try {
                        if (manager.print(name, new PdfPrintAdapter(printable, name, pageCount), null) == null) {
                            throw new IllegalStateException("인쇄 창을 표시할 수 없습니다.");
                        }
                        result.success(true);
                    } catch (RuntimeException error) {
                        printable.delete();
                        result.error("print", error.getLocalizedMessage(), null);
                    }
                    notifyIncomingDocument();
                });
            } catch (IOException | RuntimeException error) {
                if (staged != null) staged.delete();
                runOnUiThread(() -> {
                    preparingPrint = false;
                    result.error("print", error.getLocalizedMessage(), null);
                    notifyIncomingDocument();
                });
            }
        });
    }

    private final class PdfPrintAdapter extends PrintDocumentAdapter {
        private final File pdf;
        private final PrintDocumentInfo info;

        PdfPrintAdapter(File pdf, String name, int pageCount) {
            this.pdf = pdf;
            info = new PrintDocumentInfo.Builder(name)
                    .setContentType(PrintDocumentInfo.CONTENT_TYPE_DOCUMENT)
                    .setPageCount(pageCount).build();
        }

        @Override
        public void onLayout(PrintAttributes previous, PrintAttributes current,
                             CancellationSignal cancellation, LayoutResultCallback callback, Bundle extras) {
            if (cancellation.isCanceled()) callback.onLayoutCancelled();
            else callback.onLayoutFinished(info, !current.equals(previous));
        }

        @Override
        public void onWrite(PageRange[] pages, ParcelFileDescriptor destination,
                            CancellationSignal cancellation, WriteResultCallback callback) {
            Runnable write = () -> {
                try (OutputStream output = new ParcelFileDescriptor.AutoCloseOutputStream(destination);
                     InputStream input = new FileInputStream(pdf)) {
                    if (!cancellation.isCanceled()) copy(input, output, MAX_PDF_BYTES);
                } catch (IOException | RuntimeException error) {
                    if (cancellation.isCanceled()) callback.onWriteCancelled();
                    else callback.onWriteFailed(error.getLocalizedMessage());
                    return;
                }
                // The spooler applies the selected range to the unchanged Native PDF.
                if (cancellation.isCanceled()) callback.onWriteCancelled();
                else callback.onWriteFinished(new PageRange[] {PageRange.ALL_PAGES});
            };
            try {
                documentIo.execute(write);
            } catch (RejectedExecutionException shutdown) {
                try { destination.close(); } catch (IOException ignored) {}
                callback.onWriteCancelled();
            }
        }

        @Override
        public void onFinish() { pdf.delete(); }
    }

    private static void copy(InputStream input, OutputStream output, long limit) throws IOException {
        if (input == null || output == null) throw new IOException("파일을 열 수 없습니다.");
        byte[] buffer = new byte[64 * 1024];
        int count;
        while ((count = input.read(buffer)) != -1) {
            if (Thread.currentThread().isInterrupted()) throw new IOException("파일 작업이 취소됐습니다.");
            limit -= count;
            if (limit < 0) throw new IOException("파일이 이 작업의 크기 제한을 초과했습니다.");
            output.write(buffer, 0, count);
        }
        output.flush();
    }

    private File dataDirectory() throws IOException {
        File directory = new File(getFilesDir(), "rhwp").getCanonicalFile();
        if (!directory.isDirectory() && !directory.mkdirs() && !directory.isDirectory()) {
            throw new IOException("앱의 문서 저장 공간을 만들 수 없습니다.");
        }
        return directory;
    }

    private File exportSource(String path) throws IOException {
        if (path == null) throw new IOException("내보낼 사본이 필요합니다.");
        File source = new File(path).getCanonicalFile();
        if (!source.getPath().startsWith(dataDirectory().getPath() + File.separator) || !source.isFile()) {
            throw new IOException("앱 내부의 문서 사본만 내보낼 수 있습니다.");
        }
        return source;
    }

    private static String exportMimeType(String name) throws IOException {
        if (name == null || name.contains("/") || name.contains("\\") || name.indexOf('\0') != -1) {
            throw new IOException("올바른 저장 파일 이름을 입력하세요.");
        }
        switch (extension(name)) {
            case "hwp": return "application/x-hwp";
            case "hwpx": return "application/hwp+zip";
            case "pdf": return "application/pdf";
            case "html": return "text/html";
            case "doc": return "application/msword";
            case "docx": return "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
            case "png": return "image/png";
            case "jpg":
            case "jpeg": return "image/jpeg";
            case "gif": return "image/gif";
            case "webp": return "image/webp";
            case "bmp": return "image/bmp";
            case "tif":
            case "tiff": return "image/tiff";
            case "svg": return "image/svg+xml";
            case "wmf": return "image/x-wmf";
            case "emf": return "image/x-emf";
            case "pcx": return "image/x-pcx";
            case "ai":
            case "eps": return "application/postscript";
            case "bin": return "application/octet-stream";
            default: throw new IOException("지원되는 내보내기 파일 이름을 입력하세요.");
        }
    }

    private static String extension(String name) {
        int dot = name.lastIndexOf('.');
        return dot < 0 ? "" : name.substring(dot + 1).toLowerCase(Locale.ROOT);
    }

    @Override
    protected void onDestroy() {
        if (documents != null) documents.setMethodCallHandler(null);
        documents = null;
        if (pending != null) complete(pending, null, new IOException("파일 선택 창이 닫혔습니다."));
        documentIo.shutdownNow();
        super.onDestroy();
    }
}
