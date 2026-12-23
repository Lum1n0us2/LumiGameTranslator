# Lumi Game Translator 0.0.4

게임 대사를 붙여 넣어 번역하는 Windows와 Android용 앱입니다. 원문 언어는 모델이 판단합니다. 화면 캡처, OCR, 게임 오버레이는 포함하지 않습니다.

## 설치

[GitHub 사전 릴리스](https://github.com/Lum1n0us2/LumiGameTranslator/releases/tag/v0.0.4)에서 운영체제에 맞는 파일을 받습니다. SHA256SUMS.txt와 파일 해시를 비교할 수 있습니다. [변경 내역과 화면 이미지](UPDATE.md)도 확인하세요.

- Windows 10/11 x64 프로그램은 ZIP 전체를 풀고 LumiGameTranslator.exe를 실행합니다. DLL을 같은 폴더에 두세요. [Edge WebView2 런타임](https://developer.microsoft.com/microsoft-edge/webview2/)과 [Visual C++ x64 재배포 패키지](https://aka.ms/vs/17/release/vc_redist.x64.exe)가 필요합니다. 로컬 추론은 AVX2, FMA, F16C, BMI2 지원 CPU를 사용합니다. 프로그램에 코드 서명은 없습니다.
- Android 9 이상 ARM64 기기는 최신 Android System WebView와 APK가 필요합니다. **v0.0.3 이하 사용자는 한 번 삭제 후 재설치**해야 합니다. 앱을 삭제하면 API 키, 번역 지침과 가져온 모델이 지워집니다. 먼저 키와 지침, 원본 GGUF를 따로 보관하세요. v0.0.4부터 같은 인증서로 서명한 새 버전은 기존 앱 위에 설치할 수 있습니다.

## 번역

Windows는 원문과 번역을 좌우로, Android는 세로·가로 방향 모두 위아래로 표시합니다. Android의 전원 버튼과 볼륨 낮추기 버튼을 함께 누르면 화면을 캡처할 수 있습니다. 화면을 공유하기 전에 원문, 번역, 번역 지침에 개인 정보가 있는지 확인하세요.

1. 설정에 API 키를 입력하면 모델 목록이 자동으로 열립니다. 원하는 모델을 고르거나 로컬 모델 파일을 연결하세요. 필요한 경우 말투와 고유명사 표기법을 **번역 지침**에 입력한 뒤 **설정 저장**을 누르세요.
2. 번역 모델과 목표 언어를 고릅니다. 대사를 입력하고 **번역하기**를 누릅니다. PC에서는 Ctrl+Enter로 실행할 수 있습니다.
3. 번역 옆 복사 버튼을 누르면 클립보드에 결과가 복사됩니다. 길이가 초과되면 원문을 나눠 번역하세요.

| 모델 | 설정 | 원문 전송 대상 |
| --- | --- | --- |
| GPT | [OpenAI API 키](https://platform.openai.com/api-keys) 입력 후 GPT 목록에서 선택 | api.openai.com |
| Gemini, Gemma | [Google AI Studio API 키](https://aistudio.google.com/apikey) 입력 후 두 목록에서 각각 선택 | generativelanguage.googleapis.com |
| Hy-MT3 1.8B | Q4_K_M 또는 Q8_0 GGUF 파일 | 없음 |

목록 조회 시 해당 서비스에 인증용 키만 보내며 원문과 지침은 보내지 않습니다. 키에 모델 조회 권한이 필요합니다. 저장한 키로 **목록 조회** 또는 **새로고침**을 누르면 목록을 다시 받습니다. Google은 `generateContent` 지원 모델을 표시합니다. OpenAI 목록은 Responses API 지원 여부를 제공하지 않아 일부 GPT 모델에서 번역이 실패할 수 있습니다. 이 경우 목록에서 다른 모델을 선택하세요. 모델에 따라 API 이용료가 다릅니다.

### 키와 번역 데이터

키와 번역 지침은 Windows DPAPI 또는 Android Keystore로 보호되며 앱을 다시 실행해도 유지됩니다. 키 입력란에 **저장됨**이 표시되면 다시 입력할 필요가 없습니다. 키를 변경하려면 새 키를 입력하고, 지우려면 해당 키 옆의 **삭제**를 선택한 다음 **설정 저장**을 누르세요.

원문과 번역 내역은 앱이 파일로 저장하지 않습니다. 클라우드 번역은 원문과 지침을 선택한 서비스로 전송합니다. OpenAI Responses에는 `store: false`를 지정합니다. Google generateContent에는 저장 여부를 지정하는 필드가 없습니다. 제공업체의 로그 보관 정책은 별도로 적용됩니다. Google의 조정 가능한 안전 필터는 꺼져 있으며, 서비스의 필수 제한은 계속 적용됩니다.

### 로컬 모델

[Tencent Hy-MT3-1.8B-GGUF](https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/tree/main)에서 모델 라이선스를 확인하고 원하는 양자화 파일을 따로 받으세요. Q4_K_M은 메모리 소모가 적고 Q8_0은 더 큰 파일을 사용합니다. 가중치는 앱에 들어 있지 않습니다. 신뢰할 수 있는 출처의 GGUF만 사용하세요.

설정의 해당 형식에 파일을 연결하고 저장한 후 메인 화면에서도 같은 형식을 고릅니다. Windows는 파일 경로를 기억합니다. Android는 선택 즉시 전용 저장 공간에 복사하므로 여유 공간이 필요하며 같은 형식의 파일을 다시 가져오면 교체됩니다. 인터넷 없이 llama.cpp로 번역합니다. 기기 메모리가 부족하면 OS가 앱을 종료할 수 있습니다.

## 소스 빌드

Rust stable, CMake 3.22 이상과 C++17 컴파일러가 필요합니다. 첫 빌드는 Cargo 패키지와 SHA-256으로 고정한 llama.cpp 소스를 내려받습니다. 공통 코어의 테스트는 저장소 루트에서 `cargo test --locked --lib`로 실행합니다.

Windows에서는 Visual Studio 2022 C++ 도구와 Windows SDK를 설치하고 PowerShell에서 실행하세요.

```powershell
cargo build --locked --release --bin lumi-translator
cmake -S native -B build -A x64
cmake --build build --config Release --target lumi_inference --parallel 4
Copy-Item build/Release/lumi_inference.dll target/release/
target/release/lumi-translator.exe
```

Android는 Linux x64에서 JDK 17, Gradle 8.11.1, Ninja, Android SDK 35와 Build Tools 35.0.0, NDK r27d를 사용합니다. ANDROID_HOME과 ANDROID_NDK_HOME을 지정합니다.

```sh
rustup target add aarch64-linux-android
scripts/android.sh
gradle -p android assembleDebug
```

서명된 개발용 APK는 android/app/build/outputs/apk/debug에 생성됩니다. GitHub Actions의 Lumi prerelease는 수동 실행 시 두 빌드를 검증합니다. main에서 publish를 선택하거나 Cargo.toml의 버전과 일치하는 v 태그를 푸시하면 [고정 키 서명](SIGNING.md) 및 에뮬레이터 검사까지 통과한 뒤 사전 릴리스에 게시합니다. 제삼자 라이선스는 notices 폴더를 참조하세요.

화면 테스트는 Python Playwright와 Chromium을 설치하고 `CHROMIUM=/usr/bin/chromium python3 tests/ui.py`로 실행합니다. 이 테스트에서는 네이티브 앱과 통신하는 부분을 모의 구현으로 대체합니다.

업데이트마다 `LUMI_SHOTS=docs/updates/0.0.4 CHROMIUM=/usr/bin/chromium python3 tests/ui.py`에서 버전을 새 번호로 바꿔 캡처하세요. UPDATE.md 상단에 새 버전의 변경 사항과 화면 이미지를 추가하세요. 배포 워크플로가 버전과 파일, 이미지 경로를 확인합니다. Android 15 에뮬레이터에 서명된 APK를 설치하고 가로·세로 화면 캡처를 검사한 뒤 `android-screenshots` 아티팩트에 저장합니다.
