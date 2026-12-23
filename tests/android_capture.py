"""Install the release APK in a clean emulator and verify real system captures."""
from io import BytesIO
from pathlib import Path
import subprocess
import time

from PIL import Image


def adb(*args):
    result = subprocess.run(['adb', *args], capture_output=True, timeout=90)
    if result.returncode:
        raise RuntimeError((result.stdout + result.stderr).decode(errors='replace')[-500:])
    return result.stdout


def capture(name, rotation):
    adb('shell', 'wm', 'user-rotation', 'lock', str(rotation))
    for attempt in range(20):
        time.sleep(2)
        png = adb('exec-out', 'screencap', '-p')
        image = Image.open(BytesIO(png)).convert('RGB')
        width, height = image.size
        Path('captures', name + '.png').write_bytes(png)
        if (width > height) != bool(rotation):
            continue
        # Look for the blue LumiTrans icon and both charcoal editor backgrounds.
        upper = image.crop((0, 0, width, height // 2))
        lower = image.crop((0, height // 2, width, height))
        colors = dict((rgb, n) for n, rgb in upper.getcolors(width * height))
        blue = sum(n for (r, g, b), n in colors.items() if r < 12 and 94 <= g <= 110 and b > 244)
        panels = [sum(n for n, (r,g,b) in half.getcolors(width * height)
                      if abs(r-36) <= 2 and abs(g-36) <= 2 and abs(b-36) <= 2)
                  for half in (upper, lower)]
        if blue > 100 and min(panels) > width * height * 0.03:
            print(f'::notice::{name} capture passed at {width}x{height}')
            return
    raise AssertionError(f'{name} did not show the translator at {width}x{height}')


if __name__ == '__main__':
    try:
        Path('captures').mkdir(exist_ok=True)
        apk, = Path('.').glob('LumiTrans-*-android-arm64.apk')
        baseline = Path('baseline/LumiTrans-1.0.0-android-arm64.apk')
        if baseline.is_file():
            adb('install', str(baseline))
        adb('install', '-r', str(apk))
        if baseline.is_file():
            print('::notice::Installed over the v1.0.0 release without uninstalling')
        adb('shell', 'wm', 'size', '1080x2400')
        adb('shell', 'wm', 'density', '420')
        adb('shell', 'input', 'keyevent', 'KEYCODE_WAKEUP')
        adb('shell', 'wm', 'dismiss-keyguard')
        adb('shell', 'am', 'start', '-W', '-n', 'dev.lumi.translator/.MainActivity')
        capture('portrait', 0)
        capture('landscape', 1)
    except Exception as exc:
        print('::error::' + str(exc).replace('\n', ' '))
        raise
