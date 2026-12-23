# Android 릴리스 서명

v0.0.4부터 패키지 `dev.lumi.translator`의 릴리스에 같은 인증서를 사용합니다. 공개 인증서의 SHA-256 지문은 아래 값과 [android/signing.sha256](android/signing.sha256)에 기록돼 있습니다.

```text
898440035b6e73c0fcca6086345921dc91e2f1e2326f11dc218908ebe8256442
```

Android SDK Build Tools 35.0.0과 JDK 17이 있는 Linux에서 `ANDROID_HOME`을 SDK 경로로 지정한 뒤 저장소 루트에서 `scripts/verify-apk.sh 경로/파일.apk`를 실행하면 서명 유효성, 지문, 정렬을 검사합니다.

## 관리자용 백업

1. 클라우드 작업 환경을 정리하기 전에 비공개 서명 폴더에서 `lumi.p12`와 `lumi.pass`를 각각 내려받습니다. 키 별칭은 `lumi`입니다.
2. PKCS#12 파일은 암호화된 오프라인 저장소에, 비밀번호는 별도의 비밀번호 관리자에 백업하세요. 두 파일 모두 채팅, Git, 릴리스, Actions 아티팩트와 로그에 올리지 마세요. Base64 인코딩으로는 내용을 숨길 수 없습니다.
3. 복원할 때 두 파일을 저장소 밖의 개인 폴더에 두고 폴더 권한을 700, 파일 권한을 600으로 설정합니다. 아래 명령으로 공개 지문을 비교하세요. 서명 키를 잃으면 기존 설치에 같은 서명으로 업데이트를 제공할 수 없습니다.

```bash
keytool -exportcert -alias lumi -keystore lumi.p12 -storepass:file lumi.pass | sha256sum
```

## GitHub Actions 자동 서명

관리 권한이 있는 계정으로 신뢰하는 컴퓨터에서 GitHub CLI에 로그인하세요. 위 두 파일이 있는 폴더에서 아래 명령을 실행합니다. 셸 디버깅과 명령 추적을 끄고 진행하세요.

```bash
gh auth login
repo=Lum1n0us2/LumiGameTranslator
base64 < lumi.p12 | tr -d '\r\n' | gh secret set LUMI_ANDROID_KEYSTORE_B64 --repo "$repo"
tr -d '\r\n' < lumi.pass | gh secret set LUMI_ANDROID_PASSWORD --repo "$repo"
gh secret list --repo "$repo"
```

[Actions Secrets](https://github.com/Lum1n0us2/LumiGameTranslator/settings/secrets/actions)에서 두 이름을 확인하세요. GitHub에서 저장한 값을 다시 읽어 백업할 수 없으므로 개인 백업은 유지합니다. 서명 키를 사용할 수 있는 워크플로와 태그를 수정할 권한은 신뢰하는 관리자에게만 부여하세요.

## 로컬 서명으로 배포

두 Secret이 모두 없으면 서명 작업이 임시 초안 릴리스에 정렬된 APK를 올리고 약 18분간 기다립니다. 하나만 등록됐거나 인증서가 다르면 배포가 중단됩니다.

1. GitHub Actions의 **LumiTrans release**에서 실행 중인 커밋을 검토한 뒤 같은 커밋을 로컬에 체크아웃합니다. GitHub CLI에 저장소 쓰기 권한이 있어야 합니다.
2. Linux에 `zstd`를 설치하고 `LUMI_SIGNING_DIR`을 두 파일이 있는 비공개 폴더의 절대 경로로 지정합니다. Android SDK의 `ANDROID_HOME` 또는 Build Tools 폴더의 `ANDROID_BUILD_TOOLS`도 지정하세요.
3. **sign** 작업 로그에 나온 초안 번호와 **android** 작업이 기록한 `unsigned.apk`의 SHA-256을 확인하고 저장소 루트에서 `scripts/sign-draft.sh 초안번호 SHA256값`을 실행합니다. 스크립트는 커밋과 해시를 확인한 뒤 로컬에서 서명합니다. 초안 본문에는 서명된 APK의 SHA-256과 서명 전후 APK의 차이만 기록합니다.
4. Actions가 APK를 복원하고 로컬에서 서명한 APK의 해시와 대조합니다. 초안을 정리하고 인증서, 서명 전후 APK 내부 파일, Android 15 화면 캡처를 검사합니다. 검사를 통과하면 Windows ZIP과 서명한 APK, 파일 해시를 게시합니다.
