import java.util.Properties

plugins {
    id("com.android.application")
}

// The Play upload key, outside the repo (~/.config/oldphonehomecam/upload-key.properties: storeFile,
// storePassword, keyAlias, keyPassword). Without it, release builds are signed with the debug key
// (for installing by hand).
val uploadKey = File(System.getProperty("user.home"), ".config/oldphonehomecam/upload-key.properties")
    .takeIf { it.isFile }
    ?.let { f -> Properties().apply { f.inputStream().use { load(it) } } }

android {
    namespace = "app.homecam"
    compileSdk = 36
    androidResources {
        localeFilters += listOf("en", "es", "pt", "de", "fr")
    }
    defaultConfig {
        applicationId = "com.oldphonehomecam.app"
        minSdk = 26
        targetSdk = 36
        versionCode = 8
        versionName = "0.8"
        // the CPU types the Rust core is built for (build-rust.sh); none other gets the app
        ndk { abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64") }
    }
    signingConfigs {
        if (uploadKey != null) {
            create("upload") {
                storeFile = file(uploadKey.getProperty("storeFile"))
                storePassword = uploadKey.getProperty("storePassword")
                keyAlias = uploadKey.getProperty("keyAlias")
                keyPassword = uploadKey.getProperty("keyPassword")
            }
        }
    }
    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.findByName("upload") ?: signingConfigs.getByName("debug")
        }
    }
    lint {
        warningsAsErrors = true
        lintConfig = file("../lint.xml")
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    val camerax = "1.7.0"
    implementation("androidx.camera:camera-core:$camerax")
    implementation("androidx.camera:camera-camera2:$camerax")
    implementation("androidx.camera:camera-lifecycle:$camerax")
    implementation("androidx.camera:camera-view:$camerax")
    implementation("androidx.lifecycle:lifecycle-service:2.11.1")
    implementation("androidx.core:core-ktx:1.17.0")
    implementation("androidx.appcompat:appcompat:1.8.0")
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("com.google.zxing:core:3.5.3")
    testImplementation("junit:junit:4.13.2")
    // the unit tests' android.jar has only stubs of org.json: the real one, to read the core's JSON
    testImplementation("org.json:json:20250517")
}
