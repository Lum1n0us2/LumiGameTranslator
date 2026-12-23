# LumiTrans 업데이트 기록

## v1.0.2

### Windows 시작 화면 수정

- **Windows 전용 업데이트**입니다. 실행 후 제목 표시줄과 흰 창만 나타나는 문제를 수정했습니다. 내장 화면에 전용 주소를 지정하고, 앱 안에서 해당 화면만 열리도록 제한했습니다.
- WebView2가 사용하는 파일을 Windows 사용자 폴더에 저장합니다. 실행 폴더에 쓰기 권한이 없어도 시작할 수 있습니다. 초기화에 실패하면 오류 안내를 표시합니다.
- GitHub Actions에서 Windows ZIP을 풀고 실제 실행 파일을 열어 번역 화면과 설정 창이 표시되는지 확인합니다.

기존 앱을 닫고 ZIP 전체를 새 폴더에 풀어 **LumiTrans.exe**를 실행하세요. API 키, 번역 지침, 로컬 모델은 기존 위치에서 계속 사용합니다. Android는 [v1.0.1](https://github.com/Lum1n0us2/LumiGameTranslator/releases/tag/v1.0.1)을 그대로 사용하세요.

### 첫 화면과 설정

![Windows 첫 실행 화면](docs/updates/1.0.2/windows-empty.png)

![Windows 설정 화면](docs/updates/1.0.2/settings.png)

<details>
<summary>번역 화면과 테마</summary>

![Windows 번역 결과](docs/updates/1.0.2/windows.png)

![Windows 밝은 테마](docs/updates/1.0.2/windows-light.png)

![Windows 로컬 번역 중](docs/updates/1.0.2/windows-translation.png)

![Windows 밝은 테마의 진행률](docs/updates/1.0.2/windows-translation-light.png)

![Windows 중단한 번역](docs/updates/1.0.2/windows-stopped.png)

</details>

<details>
<summary>모델과 번역 지침</summary>

![Windows 모델 선택](docs/updates/1.0.2/windows-models.png)

![Windows Gemini 설정](docs/updates/1.0.2/windows-gemini.png)

![Windows Gemma 설정](docs/updates/1.0.2/windows-gemma.png)

![Windows 로컬 모델 관리](docs/updates/1.0.2/windows-downloads.png)

![Windows 모델 다운로드](docs/updates/1.0.2/windows-progress.png)

![Windows 번역 지침](docs/updates/1.0.2/windows-instructions.png)

![Windows 지침 글자 수 안내](docs/updates/1.0.2/windows-limit.png)

</details>

위 이미지는 Windows 실행 파일에 포함하는 화면을 Chromium에서 예시 데이터로 캡처한 것입니다. 실제 실행 파일의 시작 화면과 설정 창 캡처는 GitHub Actions의 `windows-screenshots` 아티팩트에서 확인할 수 있습니다.

<!-- archive -->

<details>
<summary>이전 버전 업데이트 기록</summary>

## v1.0.1

### 긴 원문 자동 분할과 번역 중단

- Windows와 Android에서 **Hy-MT3 1.8B Q4_K_M, Q8_0**을 사용할 때 긴 글을 한 번에 붙여넣을 수 있습니다. 줄바꿈과 문장 경계를 우선해 나누고 완료한 번역을 순서대로 붙입니다.
- 원문과 번역 지침을 함께 토큰으로 세고, 각 구간에 같은 지침을 적용합니다. 번역 결과가 길어지면 해당 구간만 다시 나눕니다. 지침 자체가 너무 길면 별도 안내가 나옵니다.
- Hy-MT3가 지침과 원문 표제를 함께 번역하던 문제를 줄이기 위해 지침을 먼저 전달하고, 번역 요청 뒤에는 원문만 넣습니다.
- **진행률**은 번역을 마친 원문 분량을 기준으로 표시합니다. **번역 중단**을 누르면 완료된 부분을 읽고 복사할 수 있습니다. 다시 시작하면 처음부터 번역합니다.
- Windows에서 모델이 지원하고 메모리가 충분하면 긴 글에 최대 8,192토큰을 사용합니다. Android는 4,096토큰을 유지합니다. 클라우드 모델의 전송 방식은 그대로입니다.

기존 사용자는 Windows ZIP을 새 폴더에 모두 풀거나 Android APK를 기존 앱 위에 설치하세요. Windows에서는 실행 파일과 DLL을 함께 교체해야 합니다.

### 로컬 번역 진행 화면

![Windows에서 로컬 번역 진행률과 중단 버튼](docs/updates/1.0.1/windows-translation.png)

| Android 번역 중 | Android 중단 후 |
| --- | --- |
| ![Android 진행률과 중단 버튼](docs/updates/1.0.1/android-translation.png) | ![완료된 구간과 원문이 남은 Android 화면](docs/updates/1.0.1/android-stopped.png) |

![Android 가로 모드 번역 중](docs/updates/1.0.1/android-landscape-translation.png)

<details>
<summary>Windows 중단 결과와 두 플랫폼의 밝은 테마</summary>

![Windows 중단 후 번역 결과](docs/updates/1.0.1/windows-stopped.png)

![Windows 밝은 테마에서 번역 중](docs/updates/1.0.1/windows-translation-light.png)

![Android 밝은 테마에서 번역 중](docs/updates/1.0.1/android-translation-light.png)

</details>

<details>
<summary>아이콘과 기본 번역 화면</summary>

![LumiTrans 아이콘](docs/updates/1.0.1/icon.png)

![Windows 첫 화면](docs/updates/1.0.1/windows-empty.png)

![Windows에서 열차 안내문을 한국어로 번역한 예시](docs/updates/1.0.1/windows.png)

| Android 첫 화면 | Android 번역 결과 |
| --- | --- |
| ![Android 첫 화면](docs/updates/1.0.1/android-empty.png) | ![Android 번역 결과](docs/updates/1.0.1/android.png) |

![Android 가로 화면](docs/updates/1.0.1/android-landscape.png)

</details>

<details>
<summary>밝은 테마</summary>

![Windows 밝은 테마](docs/updates/1.0.1/windows-light.png)

![Android 밝은 테마](docs/updates/1.0.1/android-light.png)

</details>

<details>
<summary>번역 지침과 글자 수 표시</summary>

![Windows 번역 지침](docs/updates/1.0.1/windows-instructions.png)

![Android 번역 지침](docs/updates/1.0.1/android-instructions.png)

![Windows 4,000자 초과 표시](docs/updates/1.0.1/windows-limit.png)

![Android 4,000자 초과 표시](docs/updates/1.0.1/android-limit.png)

</details>

<details>
<summary>모델 선택과 API 설정</summary>

![Windows 번역 모델](docs/updates/1.0.1/windows-models.png)

![Android 번역 모델](docs/updates/1.0.1/android-models.png)

![Windows GPT 설정](docs/updates/1.0.1/settings.png)

![Android GPT 설정](docs/updates/1.0.1/android-settings.png)

![Windows Gemini 설정](docs/updates/1.0.1/windows-gemini.png)

![Android Gemini 설정](docs/updates/1.0.1/android-gemini.png)

![Windows Gemma 설정](docs/updates/1.0.1/windows-gemma.png)

![Android Gemma 설정](docs/updates/1.0.1/android-gemma.png)

</details>

<details>
<summary>로컬 모델 관리</summary>

![Windows 모델 설치와 삭제](docs/updates/1.0.1/windows-downloads.png)

![Android 모델 설치와 삭제](docs/updates/1.0.1/android-downloads.png)

![Windows 다운로드 진행률](docs/updates/1.0.1/windows-progress.png)

![Android 다운로드 진행률](docs/updates/1.0.1/android-progress.png)

</details>

앱에 내장되는 화면을 Chromium에서 캡처했습니다. 예시 원문과 번역 지침, 테스트용 모델 목록과 진행 상태를 사용했습니다. 진행 막대와 중단 버튼에 [Lucian UX/UI #083](https://lucianlabs.dev/uxui-prompt/#083)과 [#086](https://lucianlabs.dev/uxui-prompt/#086)을 적용했습니다.

## v1.0.0

### LumiTrans 정식 출시

![파란색 픽셀 T 아이콘](docs/updates/1.0.0/icon.png)

- 앱 이름을 **LumiTrans**로 바꿨습니다. Windows 창과 실행 파일, Android 홈 화면과 다운로드 알림에 새 이름을 적용했습니다.
- 이메일, 문서, 일상 대화 등 원하는 글을 붙여넣을 수 있도록 원문 입력 안내를 바꿨습니다. 번역 지침에는 문체와 제품명, 회사명 표기 방법을 예시로 넣었습니다.
- 작은 Android 화면에서도 상단의 **모델**과 **설정** 버튼을 한 줄로 표시합니다.

### 기존 사용자 업데이트

- Windows에서는 ZIP 전체를 풀고 **LumiTrans.exe**를 실행하세요. 저장한 API 키와 번역 지침, 내려받은 모델은 기존 위치에서 읽습니다.
- Android v0.0.4부터 v0.0.8까지는 기존 앱 위에 APK를 설치하세요. 패키지와 서명을 유지했습니다. v0.0.3 이하에서는 키와 지침을 따로 보관한 뒤 기존 앱을 삭제하고 설치하세요.

### 번역 화면

![Windows 첫 화면](docs/updates/1.0.0/windows-empty.png)

![Windows에서 열차 안내문을 한국어로 번역한 예시](docs/updates/1.0.0/windows.png)

| Android 첫 화면 | Android 번역 결과 |
| --- | --- |
| ![Android 첫 화면](docs/updates/1.0.0/android-empty.png) | ![Android 번역 결과](docs/updates/1.0.0/android.png) |

![Android 가로 화면](docs/updates/1.0.0/android-landscape.png)

<details>
<summary>밝은 테마</summary>

![Windows 밝은 테마](docs/updates/1.0.0/windows-light.png)

![Android 밝은 테마](docs/updates/1.0.0/android-light.png)

</details>

<details>
<summary>번역 지침과 글자 수 표시</summary>

![Windows 번역 지침](docs/updates/1.0.0/windows-instructions.png)

![Android 번역 지침](docs/updates/1.0.0/android-instructions.png)

![Windows 4,000자 초과 표시](docs/updates/1.0.0/windows-limit.png)

![Android 4,000자 초과 표시](docs/updates/1.0.0/android-limit.png)

</details>

<details>
<summary>모델 선택과 API 설정</summary>

![Windows 번역 모델](docs/updates/1.0.0/windows-models.png)

![Android 번역 모델](docs/updates/1.0.0/android-models.png)

![Windows GPT 설정](docs/updates/1.0.0/settings.png)

![Android GPT 설정](docs/updates/1.0.0/android-settings.png)

![Windows Gemini 설정](docs/updates/1.0.0/windows-gemini.png)

![Android Gemini 설정](docs/updates/1.0.0/android-gemini.png)

![Windows Gemma 설정](docs/updates/1.0.0/windows-gemma.png)

![Android Gemma 설정](docs/updates/1.0.0/android-gemma.png)

</details>

<details>
<summary>로컬 모델 관리</summary>

![Windows 모델 설치와 삭제](docs/updates/1.0.0/windows-downloads.png)

![Android 모델 설치와 삭제](docs/updates/1.0.0/android-downloads.png)

![Windows 다운로드 진행률](docs/updates/1.0.0/windows-progress.png)

![Android 다운로드 진행률](docs/updates/1.0.0/android-progress.png)

</details>

앱에 내장되는 화면을 Chromium에서 캡처했습니다. 원문과 번역, 지침은 예시이며 모델 목록과 다운로드 진행률에는 테스트 데이터를 사용했습니다.

## v0.0.8

### 새 픽셀 T 아이콘과 화면

![파란 바탕의 흰색 픽셀 T](docs/updates/0.0.8/icon.png)

- Windows 실행 파일과 Android 런처, 앱 상단에 파란색 픽셀 T 아이콘을 적용했습니다.
- 밝은 테마와 어두운 테마에 단색 버튼, 얇은 테두리와 선 아이콘을 적용했습니다. 화면 위쪽의 해 또는 달 버튼으로 테마를 바꿉니다.
- 언어 이름 옆에 ZH, JA, EN, KO를 함께 표시합니다. Windows에서는 원문과 번역을 좌우로, Android에서는 위아래로 읽습니다.

### 글자 수 변경

- **원문**의 4,000자 제한과 글자 수 표시를 없앴습니다. 긴 글도 원문 전체를 한 번에 전달합니다. 클라우드 이용료가 늘 수 있으며, 선택한 모델의 토큰 한도를 넘으면 원문을 나누거나 지침을 줄여야 합니다.
- **설정 → 번역 지침**에 최대 **4,000자**를 저장할 수 있습니다. 초과한 내용은 입력창에 남겨 두고 빨간색으로 표시합니다. 표시된 글자 수만큼 줄이면 다시 저장할 수 있습니다.
- Android v0.0.4~v0.0.7 사용자는 기존 앱을 삭제하지 말고 그 위에 설치하세요.

### 번역 화면

![Windows 어두운 테마](docs/updates/0.0.8/windows.png)

![Windows 밝은 테마](docs/updates/0.0.8/windows-light.png)

| Android 어두운 테마 | Android 밝은 테마 |
| --- | --- |
| ![Android 어두운 테마](docs/updates/0.0.8/android.png) | ![Android 밝은 테마](docs/updates/0.0.8/android-light.png) |

![Android 가로 화면](docs/updates/0.0.8/android-landscape.png)

### 번역 지침

![Windows 지침 편집과 글자 수](docs/updates/0.0.8/windows-instructions.png)

![Windows 지침 초과 표시](docs/updates/0.0.8/windows-limit.png)

| Android 지침 편집 | Android 지침 초과 표시 |
| --- | --- |
| ![Android 번역 지침](docs/updates/0.0.8/android-instructions.png) | ![Android 지침 초과 표시](docs/updates/0.0.8/android-limit.png) |

<details>
<summary>모델 선택과 API 설정</summary>

![Windows 번역 모델](docs/updates/0.0.8/windows-models.png)

![Android 번역 모델](docs/updates/0.0.8/android-models.png)

![Windows GPT 설정](docs/updates/0.0.8/settings.png)

![Android GPT 설정](docs/updates/0.0.8/android-settings.png)

![Windows Gemini 설정](docs/updates/0.0.8/windows-gemini.png)

![Android Gemini 설정](docs/updates/0.0.8/android-gemini.png)

![Windows Gemma 설정](docs/updates/0.0.8/windows-gemma.png)

![Android Gemma 설정](docs/updates/0.0.8/android-gemma.png)

</details>

<details>
<summary>로컬 모델 관리</summary>

![Windows 모델 설치와 삭제](docs/updates/0.0.8/windows-downloads.png)

![Android 모델 설치와 삭제](docs/updates/0.0.8/android-downloads.png)

![Windows 다운로드 진행률](docs/updates/0.0.8/windows-progress.png)

![Android 다운로드 진행률](docs/updates/0.0.8/android-progress.png)

</details>

앱에 내장되는 화면을 Chromium에서 캡처했습니다. 예시 원문과 지침, 테스트용 모델 목록과 모의 다운로드 상태를 사용했습니다. 복사 버튼과 지침 글자 수 표시에는 [Lucian UX/UI #008](https://lucianlabs.dev/uxui-prompt/#008)과 [#467](https://lucianlabs.dev/uxui-prompt/#467)을 적용했습니다.

## v0.0.7

### 번역 모델을 별도 메뉴에서 선택

- 화면 위쪽의 **모델**을 누르면 GPT, Gemini, Gemma와 로컬 Hy-MT3의 두 가지 형식이 표시됩니다. 클라우드 모델은 저장해 둔 목록에서 세부 모델까지 고를 수 있습니다.
- 라임색 테두리로 선택한 모델을 확인하고 **모델 적용**을 누르세요. **닫기**를 누르면 이전 선택을 유지합니다.
- API 키와 모델별 추론 단계는 **설정 → API 설정**에서 관리합니다. **설정 → 번역 지침**에 저장한 말투와 용어 규칙도 그대로 적용됩니다.

![Windows 번역 모델 메뉴](docs/updates/0.0.7/windows-models.png)

![Android 번역 모델 메뉴](docs/updates/0.0.7/android-models.png)

### 원문 언어와 번역 언어 선택

- 두 목록에서 **중국어, 일본어, 영어, 한국어**를 선택합니다. 첫 실행은 **중국어 → 한국어**입니다. 선택한 언어와 모델은 다음 실행에도 유지됩니다.
- 가운데 화살표를 누르거나 반대편 언어를 선택하면 번역 방향이 바뀝니다. 입력한 원문은 그대로 두고 이전 번역 결과를 지웁니다.
- Hy-MT3에서 한국어 원문을 그대로 돌려주는 경우를 줄이기 위해 중국어로 번역할 때 Tencent의 중국어 지시문 형식을 사용합니다.
- 이전 버전에서 저장한 중국어 간체·번체는 중국어로 통합합니다. 그 외에 이번 목록에서 빠진 번역 언어는 한국어로 설정합니다.
- Android v0.0.4~v0.0.6 사용자는 기존 앱을 삭제하지 말고 그 위에 설치하세요.

![Windows 원문 언어와 번역 언어 선택](docs/updates/0.0.7/windows.png)

![Android 세로 화면과 언어 전환 버튼](docs/updates/0.0.7/android.png)

![Android 가로 화면과 언어 전환 버튼](docs/updates/0.0.7/android-landscape.png)

<details>
<summary>API 설정과 번역 지침</summary>

![Windows GPT 설정](docs/updates/0.0.7/settings.png)

![Android GPT 설정](docs/updates/0.0.7/android-settings.png)

![Windows Gemini 설정](docs/updates/0.0.7/windows-gemini.png)

![Android Gemini 설정](docs/updates/0.0.7/android-gemini.png)

![Windows Gemma 설정](docs/updates/0.0.7/windows-gemma.png)

![Android Gemma 설정](docs/updates/0.0.7/android-gemma.png)

![Windows 번역 지침](docs/updates/0.0.7/windows-instructions.png)

![Android 번역 지침](docs/updates/0.0.7/android-instructions.png)

</details>

<details>
<summary>로컬 모델 설치 및 진행률</summary>

![Windows 로컬 모델 관리](docs/updates/0.0.7/windows-downloads.png)

![Windows 다운로드 진행률](docs/updates/0.0.7/windows-progress.png)

![Android 로컬 모델 관리](docs/updates/0.0.7/android-downloads.png)

![Android 다운로드 진행률](docs/updates/0.0.7/android-progress.png)

</details>

앱에 내장되는 화면을 Chromium에서 캡처했습니다. 예시 원문과 번역, 테스트용 모델 목록, 모의 다운로드 상태를 사용했습니다.

## v0.0.6

### API 설정과 번역 지침을 두 탭으로 분리

- **설정 → API 설정**에서 GPT, Gemini, Gemma, 로컬 중 하나를 선택하면 해당 모델의 설정만 보입니다. 메인 화면에서 사용 중인 모델을 먼저 보여 줍니다.
- **추론 단계** 슬라이더는 선택한 모델에 맞는 단계를 표시합니다. 예를 들어 GPT-5.4 mini는 끔부터 최상까지, Gemini 2.5는 토큰 예산으로 조절합니다. 높은 값을 선택하면 시간과 비용이 늘 수 있습니다.
- 추론 단계는 모델별로 저장합니다. **기본**으로 돌리면 API 기본값을 사용합니다. 앱에서 조절을 지원하지 않는 모델에는 추론 옵션을 보내지 않습니다.
- **번역 지침** 탭에서 모든 모델에 적용할 말투와 용어 규칙을 편집하고 글자 수를 확인할 수 있습니다. 메인 화면에서 **번역 지침 적용 중**을 눌러 바로 열 수도 있습니다.
- 탭을 오가며 편집한 다음 **설정 저장**을 한 번 누르세요. 기존 키와 지침은 그대로 사용할 수 있습니다. Android v0.0.4와 v0.0.5 사용자는 앱을 삭제하지 말고 그 위에 설치하세요.

### GPT 추론 단계와 번역 지침

![Windows GPT 모델의 추론 단계를 높음으로 선택](docs/updates/0.0.6/settings.png)

![Android GPT 모델의 추론 단계](docs/updates/0.0.6/android-settings.png)

![Windows 번역 지침 편집과 글자 수](docs/updates/0.0.6/windows-instructions.png)

![Android 번역 지침 편집과 글자 수](docs/updates/0.0.6/android-instructions.png)

<details>
<summary>Gemini 2.5 토큰 예산과 Gemma 4 추론 단계</summary>

![Windows Gemini 2.5 토큰 예산](docs/updates/0.0.6/windows-gemini.png)

![Android Gemini 2.5 토큰 예산](docs/updates/0.0.6/android-gemini.png)

![Windows Gemma 4 추론 단계](docs/updates/0.0.6/windows-gemma.png)

![Android Gemma 4 추론 단계](docs/updates/0.0.6/android-gemma.png)

</details>

<details>
<summary>API 설정 → 로컬에서 모델 다운로드</summary>

![Windows 로컬 모델 관리](docs/updates/0.0.6/windows-downloads.png)

![Windows 로컬 모델 다운로드](docs/updates/0.0.6/windows-progress.png)

![Android 로컬 모델 관리](docs/updates/0.0.6/android-downloads.png)

![Android 로컬 모델 다운로드](docs/updates/0.0.6/android-progress.png)

</details>

<details>
<summary>Windows와 Android 번역 화면</summary>

![Windows 번역 화면](docs/updates/0.0.6/windows.png)

![Android 세로 화면](docs/updates/0.0.6/android.png)

![Android 가로 화면](docs/updates/0.0.6/android-landscape.png)

</details>

위 이미지는 앱에 내장되는 화면을 Chromium에서 캡처했습니다. 테스트용 모델 목록과 지침, 모의 다운로드 상태를 사용했습니다.

## v0.0.5

### 설정에서 바로 받는 로컬 모델

- **번역 모델**에서 Hy-MT3를 선택하고 **모델 받기**를 누르세요. 설정에서 Q4_K_M(약 1.35 GB) 또는 Q8_0(약 1.91 GB)을 선택하면 Tencent의 Hugging Face 저장소에서 내려받습니다.
- 다운로드가 끝나면 파일 크기와 SHA-256을 확인하고 모델을 자동으로 연결합니다. 별도로 설정을 저장할 필요가 없습니다. 이후에는 인터넷이나 API 키 없이 번역할 수 있습니다.
- 다운로드한 용량, 진행률, 속도를 표시합니다. **일시정지**한 파일은 재실행 후에도 **이어받기**로 마저 받을 수 있습니다. **취소**하면 임시 파일을 지웁니다.
- Android에서는 데이터 요금이 발생할 수 있는 연결에서 다운로드 전에 확인합니다. 다른 앱으로 전환해도 다운로드를 계속합니다.
- v0.0.4에서 연결한 모델은 그대로 사용할 수 있습니다. Android는 앱을 삭제하지 말고 기존 버전 위에 설치하세요.

![Windows 모델 설치 및 삭제](docs/updates/0.0.5/windows-downloads.png)

![Windows 다운로드 진행률과 일시정지](docs/updates/0.0.5/windows-progress.png)

![Android 모델 설치 및 삭제](docs/updates/0.0.5/android-downloads.png)

![Android 다운로드 진행률과 일시정지](docs/updates/0.0.5/android-progress.png)

### 번역 화면과 설정

![Windows 번역 화면](docs/updates/0.0.5/windows.png)

![Windows 번역 설정](docs/updates/0.0.5/settings.png)

![Windows GPT 모델 목록](docs/updates/0.0.5/windows-models.png)

![Android 세로 화면](docs/updates/0.0.5/android.png)

![Android 가로 화면](docs/updates/0.0.5/android-landscape.png)

![Android 번역 설정](docs/updates/0.0.5/android-settings.png)

![Android Google 모델 목록](docs/updates/0.0.5/android-models.png)

앱에 포함된 화면을 Chromium에서 캡처했습니다. 원문과 모델 목록은 예시이며 다운로드 진행률은 테스트용 값입니다.

## v0.0.4

### API 키로 모델 불러오기

- Windows와 Android에서 API 키를 입력하면 해당 서비스에 모델 목록을 요청합니다. OpenAI에서는 GPT를, Google에서는 Gemini와 Gemma를 각각 선택할 수 있습니다.
- **설정 저장**을 누르면 키와 모델 목록, 선택한 모델을 암호화해 보관합니다. 다시 실행한 뒤 **새로고침**을 누르면 키를 재입력하지 않고 목록을 갱신합니다.
- 키를 바꾸면 이전 조회 결과를 비웁니다. 조회 권한이 없거나 사용 가능한 모델이 없으면 해당 키 아래에 이유를 표시합니다.

![Windows에서 GPT 모델을 선택한 화면](docs/updates/0.0.4/windows-models.png)

![Android의 Gemini와 Gemma 선택 목록](docs/updates/0.0.4/android-models.png)

### Android 고정 서명

v0.0.4부터 [같은 인증서](SIGNING.md)로 서명한 APK만 배포합니다. v0.0.3 이하에서 옮길 때는 기존 앱을 한 번 삭제해야 합니다. 삭제 전에 API 키와 번역 지침, 원본 GGUF 파일을 따로 보관하세요.

로컬에서 서명할 때 GitHub Actions는 서명한 APK의 해시와 내부 파일을 확인한 뒤 에뮬레이터에서 설치를 검사합니다.

### 번역 화면과 설정

![Windows 번역 화면](docs/updates/0.0.4/windows.png)

![Windows 번역 설정](docs/updates/0.0.4/settings.png)

![Android 세로 화면](docs/updates/0.0.4/android.png)

![Android 가로 화면](docs/updates/0.0.4/android-landscape.png)

![Android 번역 설정](docs/updates/0.0.4/android-settings.png)

앱에 포함된 화면을 Chromium에서 예시 원문과 모의 API 응답으로 캡처했습니다. 실제 모델 목록은 계정과 지역에 따라 달라집니다.

## v0.0.3

### Android 화면 캡처와 크기 조정

- 앱 전체에서 스크린샷을 차단하던 설정을 제거했습니다. 캡처를 공유할 때 원문과 번역 지침이 노출되지 않도록 주의하세요.
- 상태 표시줄, 카메라 영역, 하단 내비게이션과 키보드를 제외한 공간에 맞춰 번역 화면 크기를 조절합니다.
- 가로 모드에서는 모델과 언어 선택을 상단 한 줄에 배치합니다. 원문과 번역은 위아래 순서를 유지하며 긴 문장은 각 영역 안에서 스크롤할 수 있습니다.
- 설정의 입력 항목만 스크롤되므로 작은 화면에서도 닫기와 저장 버튼을 찾기 쉽습니다.

![Android 세로 화면](docs/updates/0.0.3/android.png)

![Android 가로 화면](docs/updates/0.0.3/android-landscape.png)

![Android에서 번역 설정을 연 화면](docs/updates/0.0.3/android-settings.png)

### 픽셀 T 아이콘

Android 런처와 Windows 실행 파일, 창, 작업 표시줄에 라임색 픽셀 T를 적용했습니다.

![픽셀 T 아이콘](docs/updates/0.0.3/icon.png)

![Windows 번역 화면](docs/updates/0.0.3/windows.png)

![Windows 설정 화면](docs/updates/0.0.3/settings.png)

위 화면은 앱에 포함된 UI를 Chromium에서 테스트용 문구로 캡처했습니다. Android 기기의 앱 아이콘 모양은 런처에 따라 달라집니다.

**설치 전 주의** — 이번 APK는 v0.0.2와 서명이 다릅니다. 기존 앱을 삭제하면 키, 지침, 앱에 복사한 모델도 삭제됩니다. 재설치 전 키와 지침, 원본 모델 파일을 준비하세요.

## v0.0.2

### 번역 화면

Windows에서는 왼쪽에 원문, 오른쪽에 번역을 표시합니다. 두 문장을 나란히 읽으면서 비교할 수 있습니다.

![Windows에서 원문과 번역을 좌우로 표시한 화면](docs/updates/0.0.2/windows.png)

Android에서는 원문을 위에, 번역을 아래에 표시합니다. 기기를 가로로 돌려도 같은 순서를 유지합니다.

![Android에서 원문과 번역을 상하로 표시한 화면](docs/updates/0.0.2/android.png)

### 번역 지침과 API 키

- **설정 → 번역 지침**에 말투와 용어 규칙을 최대 1,500자까지 저장할 수 있습니다. GPT, Gemini, Gemma, Hy-MT3에 공통으로 적용합니다. 지침을 비우면 기본 번역으로 돌아갑니다.
- 번역 화면에서 **번역 지침 적용 중**을 누르면 지침을 바로 수정할 수 있습니다.
- 앱을 다시 열면 저장된 키를 재사용합니다. 키 값은 화면에 다시 불러오지 않습니다. 지침이나 테마를 바꿔도 기존 키가 유지됩니다.
- 키를 바꾸려면 새 키를 입력한 뒤 저장하세요. 키를 지우려면 **삭제 → 설정 저장**을 선택하세요. 저장하기 전까지는 취소할 수 있습니다.

![번역 지침 입력란과 저장된 키의 교체 및 삭제 화면](docs/updates/0.0.2/settings.png)

위 이미지는 앱에 포함된 화면을 Chromium에서 캡처한 것입니다. 예시 번역과 키 저장 상태는 테스트용 데이터입니다.

### API 요청

- OpenAI Responses의 모든 번역 요청은 `store: false`를 유지합니다. 이 API에는 안전 기능을 끄는 불리언 옵션이 없습니다.
- Gemini와 Gemma에서 사용하는 Google generateContent는 `store` 필드를 지원하지 않습니다. 조정 가능한 네 가지 안전 필터의 임계값을 `OFF`로, `enableEnhancedCivicAnswers`를 `false`로 지정합니다.
- 클라우드 모델에는 원문과 지침을 함께 보냅니다. 제공업체의 필수 제한과 로그 보관 정책은 계속 적용됩니다. 로컬 번역은 외부 API를 호출하지 않습니다.

### Android 설치 전 확인

v0.0.1과 v0.0.2의 APK 서명이 다릅니다. 기존 버전을 삭제하면 저장된 키와 앱에 복사한 모델도 삭제됩니다. 재설치 전에 원본 모델 파일과 API 키를 다시 사용할 수 있는지 확인하세요.

</details>
