# Lumi Game Translator 업데이트 기록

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

앱에 포함된 화면을 Chromium에서 예시 대사와 모의 API 응답으로 캡처했습니다. 실제 모델 목록은 계정과 지역에 따라 달라집니다.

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
