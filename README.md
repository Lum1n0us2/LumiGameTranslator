# LumiTrans

LumiTrans는 Windows와 Android에서 이메일, 문서, 안내문, 일상 대화를 번역하는 앱입니다. 중국어, 일본어, 영어, 한국어 중에서 원문 언어와 번역 언어를 고르세요. GPT, Gemini, Gemma를 연결하거나 Hy-MT3를 내려받아 기기에서 번역할 수 있습니다.

![LumiTrans로 열차 안내문을 번역하는 중](docs/updates/1.0.2/windows-translation.png)

## 설치

Windows 최신 버전은 [v1.0.2](https://github.com/Lum1n0us2/LumiGameTranslator/releases/tag/v1.0.2), Android 최신 버전은 [v1.0.1](https://github.com/Lum1n0us2/LumiGameTranslator/releases/tag/v1.0.1)입니다. SHA256SUMS.txt와 파일 해시를 비교할 수 있습니다. [변경 내역과 화면 이미지](UPDATE.md)도 확인하세요.

- Windows 10/11 x64 프로그램은 `LumiTrans-1.0.2-windows-x64.zip` 전체를 풀고 `LumiTrans.exe`를 실행합니다. DLL을 같은 폴더에 두세요. [Edge WebView2 런타임](https://developer.microsoft.com/microsoft-edge/webview2/)과 [Visual C++ x64 재배포 패키지](https://aka.ms/vs/17/release/vc_redist.x64.exe)가 필요합니다. 로컬 추론은 AVX2, FMA, F16C, BMI2 지원 CPU를 사용합니다. 프로그램에 코드 서명은 없습니다.
- Android 9 이상 ARM64 기기는 Android System WebView를 최신으로 업데이트한 뒤 `LumiTrans-1.0.1-android-arm64.apk`를 설치하세요. **v0.0.3 이하 사용자는 한 번 삭제 후 재설치**해야 합니다. 앱을 삭제하면 API 키, 번역 지침과 가져온 모델이 지워집니다. 먼저 키와 지침, 원본 GGUF를 따로 보관하세요. v0.0.4부터 같은 인증서로 서명한 새 버전은 기존 앱 위에 설치할 수 있습니다.

### Windows에서 흰 창만 보일 때

1. 기존 앱을 닫고 v1.0.2 ZIP 전체를 새 폴더에 압축 해제한 뒤 그 폴더의 `LumiTrans.exe`를 실행하세요. 화면 아래 버전이 **v1.0.2**인지 확인하세요.
2. WebView2 초기화 오류가 계속되면 [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)을 복구하거나 설치하세요. 사용자 데이터 폴더를 지울 필요는 없습니다.

## 번역

Windows는 원문과 번역을 좌우로, Android는 세로·가로 방향 모두 위아래로 표시합니다. Android의 전원 버튼과 볼륨 낮추기 버튼을 함께 누르면 화면을 캡처할 수 있습니다. 화면을 공유하기 전에 원문, 번역, 번역 지침에 개인 정보가 있는지 확인하세요.

1. **설정 → API 설정**에서 GPT, Gemini 또는 Gemma를 고릅니다. 키를 입력하면 모델 목록을 자동으로 불러옵니다. 원하는 모델을 선택하고 필요하면 **추론 단계**를 조절하세요. 키 없이 번역하려면 아래의 **로컬 모델** 안내를 따르세요.
2. **번역 지침** 탭에서 말투와 고유명사 표기 규칙을 최대 4,000자까지 저장할 수 있습니다. 한도를 넘긴 부분은 빨간색으로 표시됩니다. 초과한 글자 수만큼 줄이면 저장 버튼이 다시 켜집니다. 모든 모델에 공통으로 적용합니다. **설정 저장**을 누르면 두 탭의 변경 사항을 함께 저장합니다.
3. 화면 위쪽의 **모델**을 누릅니다. GPT, Gemini, Gemma는 저장된 목록에서 세부 모델을 고를 수 있습니다. Hy-MT3는 설치한 형식을 고르세요. 왼쪽 원이 채워진 항목을 확인하고 **모델 적용**을 누릅니다.
4. **원문 언어**와 **번역 언어**를 고릅니다. 두 언어 사이의 화살표를 누르면 번역 방향이 바뀝니다. 원문을 입력하고 **번역하기**를 누르세요. PC에서는 Ctrl+Enter로 실행할 수 있습니다.
5. 번역 옆 복사 버튼을 누르면 클립보드에 결과가 복사됩니다.

**원문에는 앱에서 정한 글자 수 제한이 없습니다.** 로컬 Hy-MT3는 긴 글을 자동으로 나눕니다. GPT, Gemini, Gemma는 원문과 지침을 한 번에 전송합니다. 클라우드 모델의 토큰 한도와 요금은 서비스마다 다릅니다. 한도를 넘으면 원문을 나누거나 지침을 줄이세요.

화면 위쪽의 해 또는 달 버튼으로 밝은 테마와 어두운 테마를 전환합니다. 마지막으로 고른 테마가 유지됩니다.

첫 실행은 **중국어 → 한국어**입니다. 모델과 언어 선택은 앱을 다시 열어도 유지됩니다. 양쪽에 같은 언어를 선택하면 원문 언어와 번역 언어가 서로 바뀝니다. 방향을 바꾸면 입력한 원문은 남고 이전 번역 결과는 지워집니다.

| 모델 | 설정 | 원문 전송 대상 |
| --- | --- | --- |
| GPT | [OpenAI API 키](https://platform.openai.com/api-keys) 입력 후 GPT 목록에서 선택 | api.openai.com |
| Gemini, Gemma | [Google AI Studio API 키](https://aistudio.google.com/apikey) 입력 후 두 목록에서 각각 선택 | generativelanguage.googleapis.com |
| Hy-MT3 1.8B | 앱에서 Q4_K_M 또는 Q8_0 다운로드 | 없음 |

목록 조회 시 해당 서비스에 인증용 키만 보내며 원문과 지침은 보내지 않습니다. 키에 모델 조회 권한이 필요합니다. 저장한 키로 **목록 조회** 또는 **새로고침**을 누르면 목록을 다시 받습니다. Google은 `generateContent` 지원 모델을 표시합니다. OpenAI 목록은 Responses API 지원 여부를 제공하지 않아 일부 GPT 모델에서 번역이 실패할 수 있습니다. 이 경우 목록에서 다른 모델을 선택하세요. 모델에 따라 API 이용료가 다릅니다.

### 모델별 추론 단계

선택한 모델에 맞춰 슬라이더 눈금이 바뀝니다. 저장한 단계는 모델별로 기억합니다. **기본**을 선택하면 추론 설정을 요청에서 빼고 API 기본값을 사용합니다. **끔**은 추론을 끌 수 있는 모델에만 표시합니다. 단계를 높이면 응답이 느려지거나 비용이 늘 수 있습니다.

- 지원하는 GPT 모델에는 `reasoning.effort`를 보냅니다. Gemini와 Gemma의 단계형 모델에는 `thinkingLevel`을 보냅니다.
- Gemini 2.5에서는 슬라이더로 추론에 사용할 토큰 예산(`thinkingBudget`)을 고릅니다. 예를 들어 2K는 2,048토큰입니다.
- 모델 목록은 API에서 받고, 조절 가능한 단계는 [앱의 모델별 지원 목록](https://github.com/Lum1n0us2/LumiGameTranslator/blob/v1.0.1/src/reasoning.rs)을 따릅니다. 목록에 없는 모델과 GPT-4.1, Gemma 3 등에는 추가 옵션을 보내지 않습니다. 로컬 Hy-MT3에는 슬라이더가 없습니다.

### 키와 번역 데이터

키와 번역 지침은 Windows DPAPI 또는 Android Keystore로 보호되며 앱을 다시 실행해도 유지됩니다. 키 입력란에 **저장됨**이 표시되면 다시 입력할 필요가 없습니다. 키를 변경하려면 새 키를 입력하고, 지우려면 해당 키 옆의 **삭제**를 선택한 다음 **설정 저장**을 누르세요.

원문과 번역 내역은 앱이 파일로 저장하지 않습니다. 클라우드 번역은 원문과 지침을 선택한 서비스로 전송합니다. OpenAI Responses에는 `store: false`를 지정합니다. Google generateContent에는 저장 여부를 지정하는 필드가 없습니다. 제공업체의 로그 보관 정책은 별도로 적용됩니다. Google의 조정 가능한 안전 필터는 꺼져 있으며, 서비스의 필수 제한은 계속 적용됩니다.

### 로컬 모델

1. **모델 → 로컬 · Hy-MT3 1.8B**에서 원하는 형식을 고르고 **모델 적용**을 누릅니다. 메인 화면에서 **모델 받기**를 누르거나 **설정 → API 설정 → 로컬**로 이동합니다.
2. **Q4_K_M**(약 1.35 GB)은 메모리 사용량이 적습니다. **Q8_0**(약 1.91 GB)은 정밀도가 더 높습니다. 사용할 모델 하나만 **다운로드**하면 됩니다. 모바일 데이터 요금이 발생할 수 있으므로 Wi-Fi를 권장합니다.
3. **설치 완료**가 표시되면 설정을 닫고 받은 모델로 번역합니다. 원문과 번역 지침은 기기에서 llama.cpp로 처리합니다. 기기 메모리가 부족하면 앱이 종료될 수 있습니다.

앱은 [Tencent 공식 저장소](https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/tree/02969629feae5b30a9c084179517a5de188f8862)에서 모델을 받아 크기와 SHA-256을 확인한 뒤 자동 연결합니다. 다운로드 요청에는 번역 API 키나 원문을 넣지 않습니다. [모델 라이선스](notices/Hy-MT3.txt)는 Apache 2.0입니다. 모델 가중치는 ZIP과 APK에 포함되지 않습니다.

- 한 번에 한 모델씩 받습니다. 설정을 닫아도 다운로드는 계속됩니다. 종료 또는 연결 중단 후에는 **이어받기**를 누르세요. 서버가 이어받기를 지원하지 않으면 처음부터 다시 받습니다.
- **취소**는 부분 파일을 지웁니다. 설치된 모델은 **삭제** 후 **삭제 확인**을 누르면 기기에서 지워집니다. 이 동작에는 **설정 저장**이 필요하지 않습니다.
- Windows에서 처음 설치하면 `%LOCALAPPDATA%\LumiTrans\models`에 저장합니다. 이전 버전의 데이터 폴더가 있으면 그 위치에서 저장한 키와 설정, 모델을 계속 사용합니다. v0.0.4의 외부 파일이 남아 있으면 계속 사용할 수 있습니다. 새로 받은 파일을 우선 사용하며 삭제해도 기존 외부 파일은 그대로 유지됩니다.
- Android는 기존 앱 전용 저장 공간을 사용합니다. v0.0.4에서 가져온 모델도 인식합니다. 앱을 삭제하면 모델과 설정이 지워집니다.

### 긴 글을 기기에서 번역하기

Q4_K_M 또는 Q8_0을 선택하고 원문 전체를 붙여넣은 다음 **번역하기**를 한 번 누르세요.

- 문서를 줄 단위로 나눕니다. 긴 줄은 문장 끝이나 공백을 우선하고, 공백 없는 긴 문장은 글자 단위로 나눕니다. 줄바꿈, 빈 줄과 들여쓰기를 보존해 결과를 원래 순서로 합칩니다.
- 같은 번역 지침을 모든 구간에 적용합니다. 각 구간은 독립적으로 번역하므로 이름이나 전문 용어의 표기를 통일하려면 지침에 적어 주세요. 지침만으로 처리 한도에 가까워지면 지침을 줄이라는 안내가 표시될 수 있습니다.
- 준비가 끝나면 **완료한 구간 수**와 **진행률**을 표시합니다. 퍼센트는 번역을 마친 원문이 차지하는 비율입니다. 첫 구간이 끝날 때까지 0%로 표시될 수 있습니다. 결과가 너무 길면 해당 구간만 더 작게 나누므로 전체 구간 수가 늘어날 수 있습니다.
- **번역 중단**을 누르면 완료된 부분까지 남습니다. 중단한 뒤 결과를 복사할 수 있습니다. **번역하기**를 다시 누르면 처음부터 시작합니다. 앱을 종료하면 작업과 결과를 보관하지 않습니다.

모델은 문서당 한 번만 불러옵니다. Android는 4,096토큰, Windows는 기본 4,096토큰으로 처리합니다. Windows에서 긴 글을 번역할 때 모델이 지원하고 가용 물리 메모리가 8 GiB 이상이면 8,192토큰을 시도합니다. 각 구간에 번역 지침과 요청 문구를 포함해 토큰 수를 계산하고 번역문을 위한 공간을 남깁니다. 로컬 번역이 실패해도 원문을 클라우드로 보내지 않습니다.

## 소스 빌드

Rust stable, CMake 3.22 이상과 C++17 컴파일러가 필요합니다. 첫 빌드는 Cargo 패키지와 SHA-256으로 고정한 llama.cpp 소스를 내려받습니다. 공통 코어의 테스트는 저장소 루트에서 `cargo test --locked --lib`로 실행합니다.

Windows에서는 Visual Studio 2022 C++ 도구와 Windows SDK를 설치하고 PowerShell에서 실행하세요.

```powershell
cargo build --locked --release --bin lumitrans
cmake -S native -B build -A x64
cmake --build build --config Release --target lumi_inference --parallel 4
Copy-Item build/Release/lumi_inference.dll target/release/
target/release/lumitrans.exe
```

Android는 Linux x64에서 JDK 17, Gradle 8.11.1, Ninja, Android SDK 35와 Build Tools 35.0.0, NDK r27d를 사용합니다. ANDROID_HOME과 ANDROID_NDK_HOME을 지정합니다.

```sh
rustup target add aarch64-linux-android
scripts/android.sh
gradle -p android assembleDebug
```

서명된 개발용 APK는 android/app/build/outputs/apk/debug에 생성됩니다. GitHub Actions의 **LumiTrans release** 워크플로에서 `windows_only`를 선택하면 Windows만 빌드합니다. Windows ZIP을 실제로 실행하고 기본 화면과 설정을 검사한 뒤 `main`에서 `publish`가 선택된 경우에만 정식으로 게시합니다. 두 플랫폼을 함께 배포할 때는 `windows_only`를 해제합니다. main에서 publish를 선택하거나 Cargo.toml의 버전과 일치하는 v 태그를 푸시하면 [고정 키 서명](SIGNING.md) 및 에뮬레이터 검사까지 통과한 뒤 정식 릴리스에 게시합니다. 제삼자 라이선스는 notices 폴더를 참조하세요.

화면 테스트는 Python Playwright와 Chromium을 설치하고 `CHROMIUM=/usr/bin/chromium python3 tests/ui.py`로 실행합니다. 이 테스트에서는 네이티브 앱과 통신하는 부분을 모의 구현으로 대체합니다.

Windows 전용 업데이트는 Windows 빌드에서 생성한 `windows.html`의 경로를 `LUMI_WINDOWS_HTML`에 지정하세요. 두 플랫폼을 함께 업데이트할 때는 이 값을 비워 둡니다. `LUMI_SHOTS=docs/updates/1.0.2 CHROMIUM=/usr/bin/chromium python3 tests/ui.py`에서 버전을 새 번호로 바꿔 캡처하세요. UPDATE.md 상단에 새 버전의 변경 사항과 화면 이미지를 추가하세요. 이전 기록이 시작되는 위치로 `<!-- archive -->` 표시를 옮기세요. Windows ZIP에는 이 표시 앞의 내용과 해당 버전의 이미지만 포함됩니다. 배포 워크플로가 버전과 파일, 이미지 경로를 확인합니다. Android 15 에뮬레이터에 서명된 APK를 설치하고 가로·세로 화면 캡처를 검사한 뒤 `android-screenshots` 아티팩트에 저장합니다.

실제 모델 검사는 GitHub Actions의 `models` 작업에서 수행합니다. Linux에서 직접 실행하려면 아래 명령을 사용하세요. 두 모델을 순서대로 총 약 3.26 GB 내려받고 번역을 검사한 뒤 지웁니다.

```sh
cmake -S native -B build/linux -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build/linux --target lumi_inference --parallel 4
LUMI_TEST_LIBRARY=build/linux/liblumi_inference.so cargo test --locked --release --test huggingface -- --ignored --nocapture
```
