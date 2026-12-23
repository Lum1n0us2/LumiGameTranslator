"""Exercise the bundled HTML against a simulated encrypted settings bridge."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1]
windows_html = os.getenv('LUMI_WINDOWS_HTML')
source = Path(windows_html or root / 'ui/index.html').read_text(encoding='utf-8')
shots = os.getenv('LUMI_SHOTS')
if shots:
    Path(shots).mkdir(parents=True, exist_ok=True)
example = 'Your train leaves at 9:30 tomorrow morning.\n\nPlease arrive at the station 15 minutes early.'
translated = '열차는 내일 오전 9시 30분에 출발합니다.\n\n출발 15분 전까지 역에 도착해 주세요.'
instructions = '자연스러운 존댓말로 번역하세요.\n시간은 오전과 오후를 구분해 표기하세요.'


def capture(page, name):
    if shots:
        page.screenshot(path=Path(shots) / (name + '.png'), scale='css', animations='disabled')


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
            } else if (data.provider === 'openai') response = {gpt:['gpt-5.4-mini','gpt-5-mini','gpt-4.1-mini']};
            else response = {gemini:['gemini-2.5-flash','gemini-3-flash-preview'],gemma:['gemma-3-27b-it','gemma-4-31b-it']};
          } else if (op === 'reasoning') {
            response = {levels:({
              'gpt-5.4-mini':['none','low','medium','high','xhigh'],
              'gpt-5-mini':['minimal','low','medium','high'],
              'gemini-2.5-flash':['0','512','2048','8192','24576'],
              'gemini-3-flash-preview':['minimal','low','medium','high'],
              'gemma-4-31b-it':['minimal','high']
            })[data]||[]};
          } else if (op === 'translate') {
            response = {text:window.testText || '문을 여세요. <b>test</b>'};
            if (data.engine==='local') {
              window.job = {id, checks:0, text:response.text};
              if (window.delayStart) {
                window.startNow = ()=>receive(id,{job:id});
                return;
              }
              response={job:id};
            }
          } else if (op === 'localStop') {
            if (job.id!==data) throw new Error('wrong stop id');
            job.cancelled=true;
          } else if (op === 'localStatus') {
            if (job.id!==data) throw new Error('wrong status id');
            job.checks++;
            if (job.cancelled) response={finished:true,cancelled:true,done:job.checks>1?2:0};
            else if (window.guideError) response={finished:true,failure:'번역 지침을 줄이세요.'};
            else if (window.holdTranslation) response={done:2,total:5,percent:42,
              delta:job.checks===1 ? window.partial : ''};
            else if (window.multi && job.checks===1) response={done:1,total:2,percent:31,delta:'첫 부분'};
            else if (window.multi) response={done:3,total:3,finished:true,delta:'\\n\\n둘째 부분 <b>세 번째</b>'};
            else response={done:1,total:1,finished:true,delta:job.text};
          } else if (op === 'downloads') {
            const state = JSON.parse(localStorage.getItem('transfers') || 'null') ||
              {active:null,items:{
                Q4_K_M:{phase:'missing',bytes:0,total:1348432160},
                Q8_0:{phase:'missing',bytes:0,total:1908528448}
              }};
            const {action,format} = data;
            const item = state.items[format];
            if (action === 'start' && window.metered && !data.allowMetered) {
              setTimeout(()=>receive(id,{metered:true}),10);
              return;
            }
            if (action === 'start') {
              if (window.failDownload) {
                item.phase='failed';
                item.message='저장 공간이 부족합니다.';
              } else if (window.holdDownload) {
                state.active=format;
                item.phase='running';
                item.bytes=Math.ceil(item.total*0.6);
              } else {
                state.active=null;
                item.phase='installed';
                item.bytes=0;
                item.path=format+'.gguf';
              }
            } else if (action === 'pause') {
              state.active=null;
              item.phase='paused';
            } else if (action === 'cancel' || action === 'delete') {
              state.active=null;
              Object.assign(item,{phase:'missing',path:null,bytes:0});
            }
            if (item && item.phase!=='failed') item.message=null;
            localStorage.setItem('transfers',JSON.stringify(state));
            response=state;
          }
          setTimeout(() => receive(id, response), 10);
        }};
    """)
    page.route('http://localhost/', lambda route: route.fulfill(body=source, content_type='text/html; charset=utf-8'))
    page.goto('http://localhost/#'+platform)
    page.wait_for_selector('#settingsButton:enabled')

    def layout():
        assert page.evaluate('document.documentElement.scrollWidth <= innerWidth')
        assert page.evaluate("""() => {
            const brand = document.querySelector('.brand').getBoundingClientRect();
            const actions = document.querySelector('.options').getBoundingClientRect();
            return brand.right <= actions.left && actions.right <= innerWidth &&
                [...document.querySelectorAll('.options button')].every(button =>
                    button.scrollWidth <= button.clientWidth && button.offsetHeight <= 44);
        }""")
        left = page.locator('#inputBox').bounding_box()
        right = page.locator('#outputBox').bounding_box()
        if platform == 'windows':
            assert left['x']+left['width'] <= right['x'] and left['y'] == right['y']
        else:
            assert left['y']+left['height'] <= right['y'] and left['x'] == right['x']
            assert page.evaluate("document.documentElement.scrollHeight <= innerHeight + 1")
            assert right['y'] + right['height'] <= page.viewport_size['height']+1

    def choose_model(family):
        page.click('#modelButton')
        page.check(f'#modelMenu [value="{family}"]')
        assert page.evaluate("""() => {
            const marked=[...document.querySelectorAll('.engineRow')].filter(row=>
                getComputedStyle(row).borderTopColor!=='rgba(0, 0, 0, 0)');
            return marked.length===1 && !!marked[0].querySelector('input:checked');
        }""")
        page.click('#applyModel')
        page.wait_for_selector('#modelMenu',state='hidden')
        assert page.evaluate("JSON.parse(localStorage.settings).engine")==family

    def direction():
        return page.input_value('#sourceLanguage'),page.input_value('#target')

    layout()
    assert page.title() == 'LumiTrans' and page.inner_text('h1') == 'LumiTrans'
    assert page.is_visible('h1')
    assert page.get_attribute('#source','placeholder')=='번역할 내용을 입력하거나 붙여넣으세요.'
    if width in (1040,375):
        capture(page,platform+'-empty')
    for field in ['#sourceLanguage','#target']:
        assert page.locator(field+' option').all_text_contents()==['중국어','일본어','영어','한국어']
    assert direction()==('Chinese','Korean')
    page.select_option('#target','Japanese')
    page.click('#swapLanguages')
    assert direction()==('Japanese','Chinese')
    page.select_option('#sourceLanguage','Chinese')
    assert direction()==('Chinese','Japanese')
    page.select_option('#target','Chinese')
    assert direction()==('Japanese','Chinese')
    page.select_option('#sourceLanguage','English')
    page.select_option('#target','Korean')
    page.reload()
    page.wait_for_selector('#modelButton:enabled')
    assert direction()==('English','Korean')
    assert page.is_hidden('#modelMenu')
    choose_model('Q4_K_M')
    assert page.is_enabled('#translate')
    page.click('#translate')
    page.wait_for_selector('#Q4_K_M .mainAction:enabled')
    assert page.locator('#Q4_K_M .mainAction').inner_text() == '다운로드'
    assert page.evaluate("document.querySelector('.settingsBody').scrollWidth <= document.querySelector('.settingsBody').clientWidth")
    page.click('#close')
    choose_model('gpt')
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
    def switch(family):
        page.click(f'[data-family="{family}"]')
        assert page.is_visible('#localModels') == (family=='local')
        if family != 'local':
            assert page.is_visible('#'+family)
            assert sum(page.is_visible('#'+f) for f in ('gpt','gemini','gemma')) == 1

    def slider(level):
        page.wait_for_selector('#effort:visible')
        page.press('#effort','Home')
        for _ in range(level):
            page.press('#effort','ArrowRight')
        assert page.input_value('#effort') == str(level)

    assert page.locator('[role=tab]').count()==2
    assert page.is_hidden('#instructions') and page.is_hidden('#localModels')
    page.fill('#openai', 'test-openai')
    switch('gemini')
    page.fill('#google', 'test-google')
    tab_position = page.locator('#apiTab').bounding_box()
    page.click('#instructionsTab')
    assert page.is_hidden('#apiPanel')
    assert page.locator('#apiTab').bounding_box() == tab_position
    page.fill('#instructions', instructions)
    assert page.inner_text('#instructionCount').startswith(str(len(instructions)))
    page.press('#instructionsTab','ArrowLeft')
    assert page.is_visible('#apiPanel')
    choices = {'gpt':'gpt-5.4-mini','gemini':'gemini-2.5-flash','gemma':'gemma-4-31b-it'}
    efforts = {'gpt':'high','gemini':'2048','gemma':'minimal'}
    for family,selected in choices.items():
        switch(family)
        page.wait_for_selector('#'+family+':enabled')
        if family in ('gpt','gemma'):
            page.wait_for_selector('#reasoning:visible')
            assert page.is_hidden('#effort') and '조절' in page.inner_text('#effortNote')
        page.select_option('#'+family,selected)
        slider({'gpt':4,'gemini':3,'gemma':1}[family])
        assert page.inner_text('#effortValue') == {'gpt':'높음','gemini':'2,048 토큰','gemma':'최소'}[family]
        if family=='gpt':
            page.select_option('#gpt','gpt-5-mini')
            page.wait_for_selector('#effort[max="4"]')
            assert page.input_value('#effort')=='0'
            slider(2)
            page.select_option('#gpt',selected)
            page.wait_for_selector('#effort[max="5"]')
            assert page.input_value('#effort')=='4'
    if width == 1040:
        page.evaluate('window.late()')
        assert page.input_value('#gpt') == choices['gpt']
    switch('local')
    assert page.is_hidden('#reasoning')
    page.evaluate('window.holdDownload=true')
    if mobile:
        page.evaluate('window.metered=true')
        page.click('#Q4_K_M .mainAction')
        page.wait_for_selector('#Q4_K_M [data-action=metered]')
        page.click('#Q4_K_M .secondary')
        page.wait_for_selector('#Q4_K_M [data-action=start]')
        page.click('#Q4_K_M .mainAction')
        page.wait_for_selector('#Q4_K_M [data-action=metered]')
        page.evaluate('window.metered=false')
    page.click('#Q4_K_M .mainAction')
    page.wait_for_selector('#Q4_K_M [data-action=pause]:enabled')
    assert page.is_disabled('#Q8_0 .mainAction')
    assert '60%' in page.inner_text('#Q4_K_M')
    page.click('#Q4_K_M .mainAction')
    page.wait_for_selector('#Q4_K_M[data-phase=paused]')
    page.click('#Q4_K_M .secondary')
    page.wait_for_selector('#Q4_K_M[data-phase=missing]')
    page.evaluate('window.failDownload=true')
    page.click('#Q4_K_M .mainAction')
    page.wait_for_selector('#Q4_K_M[data-phase=failed]')
    assert '저장 공간' in page.inner_text('#Q4_K_M')
    page.evaluate('window.failDownload=false')
    page.click('#Q4_K_M .mainAction')
    page.wait_for_selector('#Q4_K_M[data-phase=running]')
    page.click('#Q4_K_M .mainAction')
    page.wait_for_selector('#Q4_K_M[data-phase=paused]')
    page.evaluate('window.holdDownload=false')
    for model in ['Q4_K_M','Q8_0']:
        page.click(f'#{model} .mainAction')
        page.wait_for_selector(f'#{model}[data-phase=installed]')
    page.click('#Q8_0 .mainAction')
    page.click('#Q8_0 .secondary')
    assert page.is_visible('#Q8_0 [data-action=delete]')
    page.click('#Q8_0 .mainAction')
    page.click('#Q8_0 [data-action=confirmDelete]')
    page.wait_for_selector('#Q8_0[data-phase=missing]')
    if width in (1040,375):
        page.eval_on_selector('#localModels', "el=>el.scrollIntoView({block:'end'})")
        page.evaluate('document.activeElement.blur()')
        capture(page,platform+'-downloads')
    page.evaluate('window.holdDownload=true')
    page.click('#Q8_0 .mainAction')
    page.wait_for_selector('#Q8_0[data-phase=running]')
    if width in (1040,375):
        page.eval_on_selector('#localModels', "el=>el.scrollIntoView({block:'end'})")
        page.evaluate('document.activeElement.blur()')
        capture(page,platform+'-progress')
    page.click('#Q8_0 .mainAction')
    page.wait_for_selector('#Q8_0[data-phase=paused]')
    page.click('button[type=submit]')
    page.wait_for_selector('#settings', state='hidden')
    page.reload()
    page.wait_for_selector('#settingsButton:enabled')
    page.click('#instructionHint')
    assert page.input_value('#instructions') == instructions
    assert page.is_visible('#instructionsPanel') and page.is_hidden('#apiPanel')
    if width in (1040,375):
        page.evaluate('document.activeElement.blur()')
        capture(page,platform+'-instructions')
    page.click('#apiTab')
    switch('local')
    assert page.is_visible('#Q4_K_M[data-phase=installed]')
    assert page.is_visible('#Q8_0[data-phase=paused]')
    for family,selected in choices.items():
        switch(family)
        service = 'openai' if family=='gpt' else 'google'
        assert not page.input_value('#'+service)
        assert page.is_visible('#remove-'+service)
        page.wait_for_selector('#effort:visible')
        assert page.input_value('#'+family) == selected
        assert page.input_value('#effort')=={'gpt':'4','gemini':'3','gemma':'1'}[family]
        if family!='gemma':
            page.click('#load-'+service)
            page.wait_for_selector('#load-'+service+':enabled')
            assert page.evaluate("calls.filter(c=>c.op==='models').at(-1).data") == {'provider':service}
            page.wait_for_selector('#effort:visible')
        assert page.input_value('#'+family)==selected
        assert page.input_value('#effort')=={'gpt':'4','gemini':'3','gemma':'1'}[family]
        assert page.evaluate("document.querySelector('.settingsBody').scrollWidth <= document.querySelector('.settingsBody').clientWidth")
        if width in (1040,375):
            page.evaluate("document.activeElement.blur(); document.querySelector('.settingsBody').scrollTop=0")
            capture(page, ('settings' if not mobile else 'android-settings') if family=='gpt' else platform+'-'+family)
    if width==375:
        page.set_viewport_size({'width':375,'height':310})
        page.focus('#google')
        page.locator('#google').scroll_into_view_if_needed()
        field = page.locator('#google').bounding_box()
        save = page.locator('button[type=submit]').bounding_box()
        assert field['y'] >= 0 and field['y'] + field['height'] <= save['y']
        assert save['y'] + save['height'] <= 310
        page.set_viewport_size({'width':width,'height':height})
    switch('local')
    page.click('#Q8_0 .mainAction')
    page.wait_for_selector('#Q8_0[data-phase=installed]')
    page.click('#close')
    page.wait_for_selector('#settings', state='hidden')
    page.click('#modelButton')
    assert page.is_checked('#modelMenu [value="gpt"]')
    assert page.inner_text('#info-Q4_K_M')==page.inner_text('#info-Q8_0')=='설치 완료'
    assert page.evaluate("document.querySelector('#modelMenu').scrollWidth <= document.querySelector('#modelMenu').clientWidth")
    for family,selected in choices.items():
        assert page.input_value('#pick-'+family)==selected
    if width in (1040,375):
        page.evaluate('document.activeElement.blur()')
        capture(page,platform+'-models')
    page.select_option('#pick-gemini','gemini-3-flash-preview')
    assert page.is_checked('#modelMenu [value="gemini"]')
    page.click('#closeModels')
    assert page.inner_text('#modelInfo')==choices['gpt']
    page.click('#modelButton')
    assert page.input_value('#pick-gemini')==choices['gemini']
    page.select_option('#pick-gpt','gpt-5-mini')
    page.click('#applyModel')
    page.wait_for_selector('#modelMenu',state='hidden')
    page.reload()
    page.wait_for_selector('#modelButton:enabled')
    assert page.inner_text('#modelInfo')=='gpt-5-mini'
    page.click('#modelButton')
    page.select_option('#pick-gpt',choices['gpt'])
    page.click('#applyModel')
    page.wait_for_selector('#modelMenu',state='hidden')
    assert page.get_attribute('#source','maxlength') is None
    assert page.locator('#count').count()==0
    long_text = 'Open the door.\n' * 700 + '끝𠮷'
    full = '가𠮷'*2000
    page.click('#instructionHint')
    if shots and width in (1040,375):
        guide = '\n'.join([
            '교통 안내문에 다음 용어를 사용하세요.',
            'Departure → 출발', 'Arrival → 도착', 'Transfer → 환승',
            'Platform → 승강장', 'Ticket office → 매표소', 'Exit → 출구',
            '', '문체', '안내문은 정중한 존댓말로 번역하세요.',
            '문의 메일에는 첫인사와 끝인사를 유지하세요.', '제목은 짧은 명사형으로 쓰세요.',
            '', '표기 규칙', '문단과 목록의 순서를 유지하세요.', '숫자와 단위는 원문을 따르세요.',
            '대괄호 안의 변수는 그대로 두세요.', '역 이름은 공식 표기를 사용하세요.',
        ])
        note = '예약 번호는 원문 그대로 유지하세요.'
        page.fill('#instructions', ('어조와 문맥을 유지하세요.\n'*280)[:3998-len(guide)]+'\n'+guide+'\n'+note,timeout=20000)
        page.eval_on_selector('#instructions','el=>el.scrollTop=el.scrollHeight')
        page.evaluate('''async () => {
            await Promise.allSettled(document.getAnimations().map(a=>a.finished));
            await new Promise(requestAnimationFrame);
        }''')
        assert page.evaluate("document.querySelector('.u467-mr').scrollTop===document.querySelector('#instructions').scrollTop")
        assert page.inner_text('.u467-mr mark')==note
        capture(page,platform+'-limit')
    page.fill('#instructions', full + '<extra>',timeout=20000)
    assert page.is_disabled('#saveSettings')
    assert page.get_attribute('#instructions','aria-invalid')=='true'
    assert page.inner_text('.u467-mr mark')=='<extra>'
    assert not page.query_selector('extra')
    page.click('#apiTab')
    assert page.is_disabled('#saveSettings') and page.is_visible('#limitError')
    page.click('#instructionsTab')
    page.fill('#instructions',full,timeout=20000)
    assert page.inner_text('#instructionCount')=='4,000 / 4,000'
    assert page.is_enabled('#saveSettings')
    page.click('#saveSettings')
    page.wait_for_selector('#settings',state='hidden')
    page.reload()
    page.wait_for_selector('#instructionHint:enabled')
    page.click('#instructionHint')
    assert page.input_value('#instructions')==full
    page.click('#close')
    page.wait_for_selector('#settings',state='hidden')
    page.fill('#source',long_text,timeout=20000)
    page.press('#source','Control+Enter')
    page.wait_for_selector('#copy:enabled')
    request=page.evaluate("calls.filter(c=>c.op==='translate').at(-1).data")
    assert request['text']==long_text and request['instructions']==full
    assert page.evaluate('document.querySelector("#source").scrollHeight > document.querySelector("#source").clientHeight')
    layout()
    page.click('#instructionHint')
    page.fill('#instructions',instructions)
    page.click('#saveSettings')
    page.wait_for_selector('#settings',state='hidden')
    page.fill('#source', 'Open the door.')
    for model in ['gpt','gemini','gemma','Q4_K_M','Q8_0']:
        choose_model(model)
        page.press('#source','Control+Enter')
        page.wait_for_selector('#copy:enabled')
        data = page.evaluate("calls.filter(c=>c.op==='translate').at(-1).data")
        assert (data['sourceLanguage'],data['target'])==direction()==('English','Korean')
        assert data['instructions'] == instructions
        assert 'key' not in data
        if model.startswith('Q'):
            assert 'effort' not in data
            assert data['path'] == model+'.gguf' and data['engine']=='local'
        else:
            assert data['effort']==efforts[model]
            assert data['engine'] == model and data['model'] == choices[model]
        assert page.inner_text('#output') == '문을 여세요. <b>test</b>'
        assert not page.query_selector('#output b')
    # Stop while loading, before the host returns the local job ID.
    page.evaluate("window.delayStart=true")
    page.click('#translate')
    page.wait_for_function('!!window.startNow')
    page.click('#stopTranslation')
    assert page.is_disabled('#stopTranslation')
    page.evaluate("window.delayStart=false;window.startNow()")
    page.wait_for_selector('#translate:enabled')
    assert '중단' in page.inner_text('#status') and page.is_disabled('#copy')
    message = example+'\n\nYour ticket is valid for one trip.\n\nKeep your ticket until you leave the station.\n\nHave a pleasant journey.'
    page.fill('#source',message)
    page.eval_on_selector('#source','el=>el.scrollTop=0')
    page.evaluate("text=>{window.holdTranslation=true;window.partial=text}", translated)
    page.focus('#translate')
    page.press('#translate','Enter')
    page.wait_for_selector('#localBar[aria-valuenow="42"]')
    assert page.is_visible('#stopTranslation') and page.is_hidden('#translate')
    assert page.is_disabled('#modelButton') and page.is_disabled('#clear')
    assert page.is_disabled('#copy') and not page.is_editable('#source')
    assert '2 / 5' in page.inner_text('#partCount')
    assert page.inner_text('#output')==translated
    layout()
    if width in (1040,375,850):
        page.evaluate("document.activeElement.blur()")
        page.wait_for_timeout(620)
        capture(page, 'android-landscape-translation' if width==850 else platform+'-translation')
    page.press('#stopTranslation','Enter')
    page.wait_for_selector('#translate:enabled')
    assert '중단' in page.inner_text('#status') and page.is_hidden('#localProgress')
    assert page.input_value('#source')==message and page.inner_text('#output')==translated
    assert page.is_enabled('#copy') and page.is_editable('#source')
    if width in (1040,375):
        page.evaluate("document.activeElement.blur()")
        capture(page,platform+'-stopped')
        page.click('#theme')
        page.click('#translate')
        page.wait_for_selector('#localBar[aria-valuenow="42"]')
        page.wait_for_timeout(620)
        capture(page,platform+'-translation-light')
        page.click('#stopTranslation')
        page.wait_for_selector('#translate:enabled')
        page.click('#theme')
    page.evaluate("window.holdTranslation=false;window.guideError=true")
    page.click('#translate')
    page.wait_for_selector('#status.error')
    assert '지침' in page.inner_text('#status') and page.is_hidden('#stopTranslation')
    page.evaluate("window.guideError=false;window.multi=true")
    page.click('#translate')
    page.wait_for_selector('#copy:enabled')
    assert page.inner_text('#output')=='첫 부분\n\n둘째 부분 <b>세 번째</b>'
    assert page.is_hidden('#localProgress') and not page.query_selector('#output b')
    page.evaluate("window.multi=false")
    page.fill('#source', 'Open the door.')
    page.click('#swapLanguages')
    assert not page.inner_text('#output') and page.input_value('#source')=='Open the door.'
    assert direction()==('Korean','English')
    page.click('#swapLanguages')
    page.click('#translate')
    page.wait_for_selector('#copy:enabled')
    if width in (1040, 375, 850):
        page.evaluate('text => window.testText = text',translated)
        choose_model('gpt')
        page.fill('#source',example)
        page.click('#translate')
        page.wait_for_selector('#copy:enabled')
        page.evaluate('document.activeElement.blur()')
        layout()
        capture(page,'android-landscape' if width == 850 else platform)
    if width in (1040,375):
        page.press('#theme','Space')
        assert page.evaluate("document.documentElement.dataset.theme")=='light'
        page.evaluate('document.activeElement.blur()')
        capture(page,platform+'-light')
        page.press('#theme','Enter')
    if mobile:
        page.evaluate("document.querySelector('#modelInfo').textContent='gemini-'+'long-model-name-'.repeat(7)")
        page.evaluate("document.querySelector('#output').textContent = '긴 문장 '.repeat(800)")
        layout()
        assert page.evaluate('document.querySelector("#output").scrollHeight > document.querySelector("#output").clientHeight')
        page.evaluate("document.querySelector('#output').textContent='복사할 번역'")
        if width == 375:
            for w,h in [(320,520),(360,640),(399,800),(400,800),(412,840),(600,900),(720,320),(640,300),(1280,720)]:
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
    choose_model('gpt')
    page.click('#settingsButton')
    slider(0)
    page.click('#remove-openai')
    page.keyboard.press('Escape')
    page.wait_for_selector('#settings',state='hidden')
    page.click('#settingsButton')
    assert not page.evaluate('document.querySelector("#openai").readOnly')
    page.wait_for_selector('#effort:visible')
    assert page.input_value('#effort')=='4'
    page.click('#remove-openai')
    page.click('#instructionsTab')
    page.fill('#instructions','')
    page.click('button[type=submit]')
    page.wait_for_selector('#settings', state='hidden')
    page.reload()
    page.wait_for_selector('#settingsButton:enabled')
    assert page.is_hidden('#instructionHint')
    page.click('#settingsButton')
    assert page.is_hidden('#remove-openai')
    assert not any(key.startswith('gpt-') for key in page.evaluate("JSON.parse(localStorage.settings).efforts"))
    switch('gemini')
    assert page.is_visible('#remove-google')
    assert page.is_disabled('#gpt') and not page.input_value('#gpt')
    if width==1040:
        page.click('#close')
        for previous,expected in [('Simplified Chinese',('Korean','Chinese')),
                                  ('Traditional Chinese',('Korean','Chinese')),
                                  ('French',('Chinese','Korean')),
                                  ('English',('Chinese','English'))]:
            page.evaluate('''target=>{
                const settings=JSON.parse(localStorage.settings);
                delete settings.sourceLanguage;
                settings.target=target;
                localStorage.settings=JSON.stringify(settings);
            }''',previous)
            page.reload()
            page.wait_for_selector('#modelButton:enabled')
            assert direction()==expected
    assert not errors, errors
    print(platform,width,'passed',flush=True)
    page.close()


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.getenv('CHROMIUM'))
    for device in [('windows',1040,680),('windows',680,510),('android',375,740),
                   ('android',320,640),('android',850,410)]:
        if not windows_html or device[0]=='windows':
            test_page(browser,*device)
    browser.close()
