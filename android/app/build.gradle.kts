plugins {
    id("com.android.application") version "8.9.2"
    id("org.jetbrains.kotlin.android") version "2.1.20"
}

android {
    namespace = "dev.lumi.translator"
    compileSdk = 35
    defaultConfig {
        applicationId = "dev.lumi.translator"
        minSdk = 28
        targetSdk = 35
        versionCode = 10
        versionName = "1.0.1"
        ndk { abiFilters += "arm64-v8a" }
    }
    sourceSets["main"].assets.srcDirs("../../ui", "../../notices")
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
}
