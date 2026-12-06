"""Execute production JNI/dispatcher ownership against a small host Bitmap fixture.

The fixture covers JNI references, native pixel copying and accounting. Android
Surface presentation still needs an Android runtime; this script does not emulate it.
"""

import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile


def run():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output', type=Path)
    args = parser.parse_args()
    package = Path(__file__).resolve().parents[1]
    fixture = package / 'test/support/android_raster'
    compiler = shutil.which('cc')
    javac = shutil.which('javac')
    java = shutil.which('java')
    if not compiler or not javac or not java:
        raise SystemExit('A C compiler and JDK are required for the JNI contract.')
    java_home = Path(javac).resolve().parents[1]
    with tempfile.TemporaryDirectory(prefix='rhwp-android-raster-', dir=args.output) as temporary:
        stage = Path(temporary)
        library = stage / 'raster.so'
        mock = stage / 'mock.so'
        flags = ['-std=c11', '-Wall', '-Wextra', '-Werror', '-fPIC', '-shared', '-pthread']
        subprocess.run([compiler, *flags, str(package / 'test/support/mock_native.c'), '-o', str(mock)], check=True)
        subprocess.run([compiler, *flags, '-D__ANDROID__', '-I', str(java_home / 'include'),
                        '-I', str(java_home / 'include/linux'), '-I', str(fixture),
                        '-I', str(package / 'src'), str(package / 'src/owner_dispatcher.c'),
                        str(package / 'src/android_raster.c'), str(fixture / 'raster_fixture.c'),
                        '-ldl', '-o', str(library)], check=True)
        subprocess.run([javac, '-J-XX:-UsePerfData', f'-J-Djava.io.tmpdir={stage}',
                        '-d', str(stage), str(fixture / 'Bitmap.java'),
                        str(fixture / 'RhwpRasterPlugin.java')], check=True)
        result = subprocess.run([java, '-Xcheck:jni', '-XX:-UsePerfData', f'-Djava.io.tmpdir={stage}',
                                 '-cp', str(stage), 'kr.rhwp.raster.RhwpRasterPlugin',
                                 str(library), str(mock)], check=True, text=True, capture_output=True)
        print(result.stdout, end='')
        if result.stderr or 'WARNING' in result.stdout:
            raise RuntimeError('JNI checker reported an error: ' + result.stderr + result.stdout)


if __name__ == '__main__':
    run()
