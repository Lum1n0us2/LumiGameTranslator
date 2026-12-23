"""Run with Python Playwright and Chromium. The platform IPC is a test double."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

source = (Path(__file__).resolve().parents[1] / 'ui/index.html').read_text(encoding='utf-8')

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROMIUM'))
    for width, height in [(880, 800), (375, 740), (320, 640)]:
        page = browser.new_page(viewport={'width': width, 'height': height},
                                reduced_motion='reduce' if width == 375 else 'no-preference')
        errors = []
        page.on('pageerror', lambda error: errors.append(str(error)))
        page.add_init_script("""
            window.calls = [];
            window.ipc = {postMessage(raw) {
              const {id,op,data} = JSON.parse(raw);
              calls.push({op,data});
              const response = op === 'translate' ? {text:'문을 여세요. <b>test</b>'}
                : op === 'pick' ? {path:data+'.gguf'} : {};
              setTimeout(() => receive(id, response), 10);
            }};
        """)
        page.route('http://localhost/', lambda route: route.fulfill(body=source, content_type='text/html; charset=utf-8'))
        page.goto('http://localhost/')
        page.wait_for_selector('#settingsButton:enabled')
        def check_layout(state):
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
            if os.getenv('LUMI_SHOTS'):
                page.screenshot(path=f'/tmp/lumi-{width}-{state}.png')
        check_layout('dark')
        page.fill('#source', 'Open the door.')
        page.press('#source', 'Control+Enter')
        page.wait_for_selector('dialog[open]')
        assert page.evaluate('document.activeElement.id') == 'openai'
        page.fill('#openai', 'test-openai')
        page.fill('#google', 'test-google')
        check_layout('settings')
        for model in ['Q4_K_M','Q8_0']:
            page.click(f'[data-pick="{model}"]')
            page.wait_for_selector(f'text="{model}.gguf"')
        page.click('button[type=submit]')
        page.wait_for_selector('dialog', state='hidden')
        for model in ['gpt','gemini','gemma','Q4_K_M','Q8_0']:
            page.select_option('#engine',model)
            page.press('#source','Control+Enter')
            page.wait_for_selector('#copy:enabled')
            data = page.evaluate("calls.filter(c=>c.op==='translate').at(-1).data")
            if model.startswith('Q'):
                assert data['path'] == model+'.gguf' and 'key' not in data and data['engine']=='local'
            else:
                assert data['key'] == ('test-openai' if model=='gpt' else 'test-google')
            assert page.inner_text('#output') == '문을 여세요. <b>test</b>'
            assert not page.query_selector('#output b')
        page.click('#copy')
        page.wait_for_selector('.is-copied')
        assert page.evaluate('calls.at(-1).data') == '문을 여세요. <b>test</b>'
        page.click('#theme')
        assert page.evaluate('document.documentElement.dataset.theme') == 'light'
        check_layout('light')
        page.click('#clear')
        assert page.is_disabled('#copy') and page.is_disabled('#translate')
        page.click('#settingsButton')
        page.keyboard.press('Escape')
        page.wait_for_selector('dialog',state='hidden')
        assert not errors, errors
        print(width, 'passed', flush=True)
        page.close()
    browser.close()
