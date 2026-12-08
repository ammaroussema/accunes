plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.accunes"
    compileSdk = 34

    defaultConfig {
        applicationId = "com.accunes"
        minSdk = 24
        targetSdk = 34
        versionCode = 2
        versionName = run {
            val cargoToml = file("../../../Cargo.toml")
            if (cargoToml.exists()) {
                Regex("""(?m)^version\s*=\s*"([^"]+)"""")
                    .find(cargoToml.readText())
                    ?.groupValues?.get(1) ?: "1.8.3"
            } else {
                "1.8.3"
            }
        }

        ndk {
            abiFilters.addAll(setOf("arm64-v8a", "armeabi-v7a", "x86_64"))
        }
    }

    signingConfigs {
        create("release") {
            val keystoreEnv = System.getenv("KEYSTORE_FILE")
            storeFile = if (keystoreEnv != null && file(keystoreEnv).exists()) {
                file(keystoreEnv)
            } else {
                rootProject.file("keystore/release.keystore")
            }
            storePassword = System.getenv("KEYSTORE_PASSWORD") ?: "accunes"
            keyAlias     = System.getenv("KEY_ALIAS")          ?: "accunes"
            keyPassword  = System.getenv("KEY_PASSWORD")       ?: "accunes"
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.getByName("release")
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    buildFeatures {
        compose = true
    }

    composeOptions {
        kotlinCompilerExtensionVersion = "1.5.8"
    }

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }

    packaging {
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.12.0")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.7.0")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.7.0")
    implementation("androidx.activity:activity-compose:1.8.2")

    val composeBom = platform("androidx.compose:compose-bom:2024.02.00")
    implementation(composeBom)
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-graphics")
    implementation("androidx.compose.ui:ui-tooling-preview")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.material:material-icons-extended")

    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.7.3")
}
