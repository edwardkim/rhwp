using System.Runtime.Intrinsics;

namespace Rhwp.WinUI;

internal static class PixelFormatSmoke
{
    public static void Run()
    {
        int cases = 0;
        foreach (int width in new[] { 1, 2, 3, 4, 5, 7, 8, 9, 63, 65 })
        foreach (int height in new[] { 1, 2, 5 })
        foreach (int padding in new[] { 0, 1, 8 })
        {
            int stride = width * 4 + padding;
            byte[] input = new byte[stride * height];
            new Random(width * 10_000 + height * 100 + padding).NextBytes(input);
            byte[] original = (byte[])input.Clone();
            byte[] result = NativeWorkerDispatcher.ToBgra(input, width, height, stride);
            Check(result.Length == width * height * 4, "packed byte count");
            Check(ReferenceEquals(input, result) == (padding == 0), "packed buffer ownership");
            if (padding != 0)
                Check(input.SequenceEqual(original), "padded source unchanged");
            for (int y = 0; y < height; y++)
            for (int x = 0; x < width; x++)
            {
                int source = y * stride + x * 4;
                int destination = (y * width + x) * 4;
                Check(result[destination] == original[source + 2], "blue");
                Check(result[destination + 1] == original[source + 1], "green");
                Check(result[destination + 2] == original[source], "red");
                Check(result[destination + 3] == original[source + 3], "alpha");
            }
            byte[] snapshot = (byte[])result.Clone();
            byte[] later = NativeWorkerDispatcher.ToBgra(new byte[input.Length], width, height, stride);
            Check(!ReferenceEquals(later, result) && result.SequenceEqual(snapshot), "later frame does not mutate pixels");
            cases++;
        }
        Console.WriteLine($"RGBA→BGRA: {cases} cases; hardware vectors: {Vector128.IsHardwareAccelerated}");
    }

    private static void Check(bool condition, string what)
    {
        if (!condition)
            throw new InvalidOperationException($"RGBA→BGRA: {what}");
    }
}
