"""Launch a Windows release and inspect its real window on an isolated CI runner."""
import ctypes
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import zipfile

from PIL import Image
from pywinauto import Desktop
import win32gui
import win32ui


def capture(hwnd, filename):
    _, _, width, height = win32gui.GetClientRect(hwnd)
    dc = win32gui.GetDC(hwnd)
    src = win32ui.CreateDCFromHandle(dc)
    dest = src.CreateCompatibleDC()
    bitmap = win32ui.CreateBitmap()
    bitmap.CreateCompatibleBitmap(src, width, height)
    original = dest.SelectObject(bitmap)
    try:
        # PW_CLIENTONLY | PW_RENDERFULLCONTENT includes the WebView2 child.
        if not ctypes.windll.user32.PrintWindow(hwnd, dest.GetSafeHdc(), 3):
            raise RuntimeError('PrintWindow failed')
        image = Image.frombuffer('RGB', (width, height), bitmap.GetBitmapBits(True), 'raw', 'BGRX')
        image.save(filename)
        return image
    finally:
        dest.SelectObject(original)
        win32gui.DeleteObject(bitmap.GetHandle())
        dest.DeleteDC()
        src.DeleteDC()
        win32gui.ReleaseDC(hwnd, dc)


def inspect_window(pid, version, shots):
    window = Desktop(backend='uia').window(process=pid, title='LumiTrans', control_type='Window')
    window.wait('visible', timeout=25)
    hwnd = window.handle
    for _ in range(20):
        time.sleep(1)
        image = capture(hwnd, shots / 'windows.png')
        colors = image.getcolors(image.width * image.height)
        blue = sum(n for n, (r,g,b) in colors if r < 20 and 85 < g < 125 and b > 235)
        panels = sum(n for n, (r,g,b) in colors if (r,g,b) == (36,36,36))
        if blue > 80 and panels > image.width * image.height * .12:
            break
    print(f'::notice::v{version} at {image.size}, blue {blue}, panels {panels}, top colors {sorted(colors,reverse=True)[:5]}')
    controls = window.descendants()
    print('::notice::Controls ' + str([(c.element_info.control_type, c.element_info.automation_id, c.window_text()[:20]) for c in controls[:18]])[:700])
    if blue <= 80 or panels < image.width * image.height * .12:
        raise RuntimeError('Windows did not paint the main screen')
    # Chromium exposes accessible names even on runtimes that omit HTML IDs.
    settings = window.child_window(title='설정', control_type='Button')
    settings.wait('visible enabled', timeout=12)
    settings.invoke()
    window.child_window(title='OpenAI API 키', control_type='Edit').wait('visible', timeout=10)
    time.sleep(1)
    dialog = capture(hwnd, shots / 'settings.png')
    if dialog.tobytes() == image.tobytes():
        raise RuntimeError('Settings did not change the rendered window')
    print('::notice::Windows translator and settings rendered')


def check(package, version):
    if not os.environ.get('GITHUB_ACTIONS'):
        raise RuntimeError('Run only on a clean Windows CI runner')
    shots = Path('captures').resolve()
    shots.mkdir(exist_ok=True)
    print('::notice::Windows ZIP SHA256 ' + hashlib.sha256(package.read_bytes()).hexdigest())
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        folder = Path(tmp)
        with zipfile.ZipFile(package) as archive:
            archive.extractall(folder)
        exe = folder / 'LumiTrans.exe'
        process = subprocess.Popen([exe], cwd=folder)
        try:
            inspect_window(process.pid, version, shots)
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=15)


if __name__ == '__main__':
    try:
        check(Path(sys.argv[1]), sys.argv[2])
    except Exception as error:
        import traceback
        line = traceback.extract_tb(error.__traceback__)[1].lineno
        print(f'::error::{type(error).__name__} near line {line} {str(error)[:260]}')
        raise
