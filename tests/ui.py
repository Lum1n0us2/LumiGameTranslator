"""Exercise the bundled HTML against a simulated encrypted settings bridge."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1]
source = (root / 'ui/index.html').read_text(encoding='utf-8')
shots = os.getenv('LUMI_SHOTS')
if shots:
    Path(shots).mkdir(parents=True, exist_ok=True)
example = 'Meet me at the north gate before sunset.\n\nBring the Moonstone. We only have one chance.'
translated = '해가 지기 전에 북문에서 만나요.\n\n월장석을 가져오세요. 기회는 한 번뿐이에요.'
instructions = '대사는 자연스러운 존댓말로 번역하세요.\nMoonstone은 ‘월장석’으로 통일하세요.'


def capture(page, name):
    if shots:
        page.screenshot(path=Path(shots) / (name + '.png'), scale='css')


def test_page(browser, platform, width, height):
    mobile = platform == 'android'
    page = browser.new_page(viewport={'width': width, 'height': height},
                            is_mobile=mobile,has_touch=mobile,device_scale_factor=2.5 if mobile else 1,
                            reduced_motion='reduce' if width == 375 else 'no-preference')
    page.set_default_timeout(5000)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    page.add_init_script("""
        window.calls = [];
        window.ipc = {postMessage(raw) {
          const {id,op,data} = JSON.parse(raw);
          calls.push({op,data});
          let response = {};
          if (op === 'load' || op === 'save') {
            // Only dummy test credentials are stored in this simulated host.
            const stored = JSON.parse(localStorage.getItem('settings') || '{}');
            if (op === 'save') {
              Object.assign(stored, data);
              localStorage.setItem('settings', JSON.stringify(stored));
            }
            const {openai, google, ...visible} = stored;
            response = {...visible,hasOpenAI:!!openai,hasGoogle:!!google,platform:location.hash.slice(1)};
          } else if (op === 'models') {
            if (data.key === 'bad') response = {error:'API 키를 확인하세요.'};
            else if (data.key === 'empty') response = {gpt:[],gemini:[],gemma:[]};
            else if (data.key === 'slow') {
              window.late = () => receive(id,{gpt:['gpt-obsolete']});
              return;
            } else if (data.provider === 'openai') response = {gpt:['gpt-4.1-mini','gpt-4.1']};
            else response = {gemini:['gemini-2.5-flash','gemini-2.5-pro'],gemma:['gemma-3-27b-it','gemma-3-12b-it']};
          } else if (op === 'translate') {
            response = {text:window.testText || '문을 여세요. <b>test</b>'};
          } else if (op === 'pick') response = {path:data+'.gguf'};
          setTimeout(() => receive(id, response), 10);
        }};
    """)
    page.route('http://localhost/', lambda route: route.fulfill(body=source, content_type='text/html; charset=utf-8'))
    page.goto('http://localhost/#'+platform)
    page.wait_for_selector('#settingsButton:enabled')

    def layout():
        assert page.evaluate('document.documentElement.scrollWidth <= innerWidth')
        left = page.locator('#inputBox').bounding_box()
        right = page.locator('#outputBox').bounding_box()
        if platform == 'windows':
            assert left['x']+left['width'] <= right['x'] and left['y'] == right['y']
        else:
            assert left['y']+left['height'] <= right['y'] and left['x'] == right['x']
            assert page.evaluate("document.documentElement.scrollHeight <= innerHeight + 1")
            assert right['y'] + right['height'] <= page.viewport_size['height']+1

    layout()
    page.fill('#source', 'Open the door.')
    page.press('#source', 'Control+Enter')
    page.wait_for_selector('dialog[open]')
    assert page.evaluate('document.activeElement.id') == 'openai'
    assert page.is_disabled('#gpt') and page.is_disabled('#load-google')
    if width == 1040:
        for key in ['bad','empty','slow']:
            page.fill('#openai', key)
            page.click('#load-openai')
            if key != 'slow':
                page.wait_for_selector('#openaiStatus.error')
                assert page.is_disabled('#gpt')
    page.fill('#openai', 'test-openai')
    page.fill('#google', 'test-google')
    page.fill('#instructions', instructions)
    choices = {'gpt':'gpt-4.1','gemini':'gemini-2.5-flash','gemma':'gemma-3-12b-it'}
    for family, selected in choices.items():
        page.wait_for_selector('#'+family+':enabled')
        page.select_option('#'+family, selected)
    if width == 1040:
        page.evaluate('window.late()')
        assert page.input_value('#gpt') == choices['gpt']
    for model in ['Q4_K_M','Q8_0']:
        page.click(f'[data-pick="{model}"]')
        page.wait_for_selector(f'text="{model}.gguf"')
    page.click('button[type=submit]')
    page.wait_for_selector('dialog', state='hidden')
    page.reload()
    page.wait_for_selector('#settingsButton:enabled')
    page.click('#instructionHint')
    assert page.input_value('#instructions') == instructions
    for service in ('openai','google'):
        assert not page.input_value('#'+service)
        assert page.is_visible('#remove-'+service)
    if width == 1040:
        capture(page, 'settings')
    if width == 375:
        capture(page, 'android-settings')
    for service in ('openai','google'):
        page.click('#load-'+service)
        page.wait_for_selector('#load-'+service+':enabled')
        assert page.evaluate('calls.at(-1)') == {'op':'models','data':{'provider':service}}
    for family, selected in choices.items():
        assert page.input_value('#'+family) == selected
    if width in (1040,375):
        page.eval_on_selector('#google' if mobile else '#openai',
                              "el=>el.closest('fieldset').scrollIntoView({block:'start'})")
        page.evaluate('document.activeElement.blur()')
        capture(page,platform+'-models')
    if width == 375:
        page.set_viewport_size({'width':375,'height':310})
        page.focus('#google')
        page.locator('#google').scroll_into_view_if_needed()
        field = page.locator('#google').bounding_box()
        save = page.locator('button[type=submit]').bounding_box()
        assert field['y'] >= 0 and field['y'] + field['height'] <= save['y']
        assert save['y'] + save['height'] <= 310
        page.set_viewport_size({'width':width,'height':height})
    page.click('button[type=submit]')
    page.wait_for_selector('dialog', state='hidden')
    page.fill('#source', 'Open the door.')
    for model in ['gpt','gemini','gemma','Q4_K_M','Q8_0']:
        page.select_option('#engine',model)
        page.press('#source','Control+Enter')
        page.wait_for_selector('#copy:enabled')
        data = page.evaluate("calls.filter(c=>c.op==='translate').at(-1).data")
        assert data['instructions'] == instructions
        assert 'key' not in data
        if model.startswith('Q'):
            assert data['path'] == model+'.gguf' and data['engine']=='local'
        else:
            assert data['engine'] == model and data['model'] == choices[model]
        assert page.inner_text('#output') == '문을 여세요. <b>test</b>'
        assert not page.query_selector('#output b')
    if width in (1040, 375, 850):
        page.evaluate('text => window.testText = text',translated)
        page.select_option('#engine','gpt')
        page.fill('#source',example)
        page.click('#translate')
        page.wait_for_selector('#copy:enabled')
        page.evaluate('document.activeElement.blur()')
        layout()
        capture(page,'android-landscape' if width == 850 else platform)
    if mobile:
        page.evaluate("document.querySelector('#modelInfo').textContent='gemini-'+'long-model-name-'.repeat(7)")
        page.evaluate("document.querySelector('#output').textContent = '긴 문장 '.repeat(800)")
        layout()
        assert page.evaluate('document.querySelector("#output").scrollHeight > document.querySelector("#output").clientHeight')
        page.evaluate("document.querySelector('#output').textContent='복사할 번역'")
        if width == 375:
            for w,h in [(320,520),(360,640),(412,840),(600,900),(720,320),(640,300),(1280,720)]:
                page.set_viewport_size({'width':w, 'height':h})
                layout()
            page.set_viewport_size({'width':width,'height':height})
    page.click('#copy')
    page.wait_for_selector('.is-copied')
    assert page.evaluate('calls.at(-1).data') == page.inner_text('#output')
    page.click('#theme')
    assert page.evaluate('document.documentElement.dataset.theme') == 'light'
    layout()
    page.click('#clear')
    assert page.is_disabled('#copy') and page.is_disabled('#translate')
    page.click('#settingsButton')
    page.click('#remove-openai')
    page.keyboard.press('Escape')
    page.wait_for_selector('dialog',state='hidden')
    page.click('#settingsButton')
    assert not page.evaluate('document.querySelector("#openai").readOnly')
    page.click('#remove-openai')
    page.fill('#instructions','')
    page.click('button[type=submit]')
    page.wait_for_selector('dialog', state='hidden')
    page.reload()
    page.wait_for_selector('#settingsButton:enabled')
    assert page.is_hidden('#instructionHint')
    page.click('#settingsButton')
    assert page.is_hidden('#remove-openai') and page.is_visible('#remove-google')
    assert page.is_disabled('#gpt') and not page.input_value('#gpt')
    assert not errors, errors
    print(platform,width,'passed',flush=True)
    page.close()


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROMIUM'))
    for device in [('windows',1040,680),('windows',680,510),('android',375,740),
                   ('android',320,640),('android',850,410)]:
        test_page(browser,*device)
    browser.close()
