"""Start the Windows ZIP on a clean CI runner and test the actual WebView2."""
import hashlib
import os
from pathlib import Path
import socket
import json
import urllib.request
import subprocess
import sys
import tempfile
import time
import zipfile

from PIL import Image
from playwright.sync_api import sync_playwright, Error as BrowserError


def check(exe, version, profile, shots):
    with socket.socket() as socket_for_port:
        socket_for_port.bind(('127.0.0.1', 0))
        port = socket_for_port.getsockname()[1]
    # These settings exist only for this test process on the isolated runner.
    env = dict(os.environ, LOCALAPPDATA=str(profile),
               WEBVIEW2_USER_DATA_FOLDER=str(profile / 'WebView2'),
               WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=f'--remote-debugging-port={port}')
    process = subprocess.Popen([exe], cwd=exe.parent, env=env)
    try:
        with sync_playwright() as pw:
            deadline = time.monotonic() + 30
            while True:
                if process.poll() is not None:
                    raise RuntimeError(f'LumiTrans exited with code {process.returncode}')
                try:
                    browser = pw.chromium.connect_over_cdp(f'http://127.0.0.1:{port}', timeout=3000)
                    break
                except BrowserError as connection_error:
                    if time.monotonic() > deadline:
                        print('::error::' + str(connection_error).splitlines()[0][:260])
                        print('::notice::WebView2 profile created ' + str((profile / 'WebView2').is_dir()))
                        try:
                            with urllib.request.urlopen(f'http://127.0.0.1:{port}/json/list',timeout=2) as f:
                                print('::notice::WebViews ' + str([(x.get('type'),x.get('url','')[:60]) for x in json.load(f)]))
                        except OSError as e:
                            print(f'::notice::DevTools status {e}')
                        subprocess.run(['powershell','-NoProfile','-Command',
                            f'$app=Get-Process -Id {process.pid}; Write-Output "::notice::Window $($app.MainWindowTitle) $($app.Responding)";'
                            f'''Get-CimInstance Win32_Process -Filter "ParentProcessId={process.pid}" | ForEach-Object {{Write-Output "::notice::Child $($_.Name), debugging $($_.CommandLine.Contains('--remote-debugging-port'))"}}'''])
                        raise RuntimeError('WebView2 did not become available')
                    time.sleep(.5)
            print(f'::notice::WebView2 {browser.version}')
            context = browser.contexts[0]
            page = context.pages[0] if context.pages else context.wait_for_event('page', timeout=15000)
            page.set_default_timeout(15000)
            try:
                page.wait_for_selector('#settingsButton:enabled')
                page.wait_for_selector('#source:visible')
                page.wait_for_selector('#output:visible')
                page.wait_for_function("document.documentElement.dataset.platform === 'windows'")
                if not page.evaluate("typeof window.ipc?.postMessage === 'function' && canPersist"):
                    raise RuntimeError('Windows settings bridge did not load')
                assert page.locator('footer').inner_text().strip().endswith('v' + version)
                left = page.locator('#inputBox').bounding_box()
                right = page.locator('#outputBox').bounding_box()
                assert left['x'] + left['width'] <= right['x'] and left['height'] > 80
                page.screenshot(path=shots / 'windows.png')
                with Image.open(shots / 'windows.png') as im:
                    colors = im.convert('RGB').getcolors(im.width * im.height)
                    assert max(n for n, _ in colors) < im.width * im.height * .95
                    assert sum(n for n,(r,g,b) in colors if r < 20 and 85 < g < 125 and b > 235) > 80
                    print(f'::notice::v{version} visible at {im.width}x{im.height}, Windows bridge ready')
                page.click('#settingsButton')
                page.wait_for_selector('#openai:visible')
                page.screenshot(path=shots / 'settings.png')
                page.click('#close')
                page.fill('#source', 'Hello')
                assert page.is_enabled('#translate')
                print('::notice::Settings and input checks passed')
            except Exception:
                state = page.evaluate("""() => ({
                    location: location.href.slice(0,50), ready:document.readyState,
                    size: document.body?.innerHTML.length, bridge:!!window.ipc,
                    title:document.title, viewport:[innerWidth,innerHeight]
                })""")
                print(f'::error::Startup state {state}')
                page.screenshot(path=shots / 'failure.png', timeout=5000)
                raise
    finally:
        if process.poll() is None:
            process.terminate()
            process.wait(timeout=15)


if __name__ == '__main__':
    try:
        package = Path(sys.argv[1]).resolve()
        version = sys.argv[2]
        shots = Path('captures').resolve()
        shots.mkdir(exist_ok=True)
        print('::notice::Windows ZIP SHA256 ' + hashlib.sha256(package.read_bytes()).hexdigest())
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
            folder = Path(tmp)
            with zipfile.ZipFile(package) as archive:
                archive.extractall(folder)
            profile = folder / 'profile'
            profile.mkdir()
            check(folder / 'LumiTrans.exe', version, profile, shots)
    except Exception as error:
        print('::error::' + str(error).splitlines()[0][:260])
        raise
