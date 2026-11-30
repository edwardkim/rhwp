package android.graphics;

import java.nio.ByteBuffer;

/** A JVM fixture for the JNI ownership and stride contract, not an Android renderer. */
public final class Bitmap {
    public enum Config { ARGB_8888 }
    public static int extraStride;
    public final int width, height, stride;
    public final ByteBuffer pixels;
    public int density = -1;
    public boolean premultiplied;

    private Bitmap(int width, int height) {
        this.width = width;
        this.height = height;
        stride = width * 4 + extraStride;
        pixels = ByteBuffer.allocateDirect(stride * height);
    }

    public static Bitmap createBitmap(int width, int height, Config config) {
        return new Bitmap(width, height);
    }

    public void setDensity(int density) { this.density = density; }
    public void setPremultiplied(boolean value) { premultiplied = value; }
}
