import java.util.Properties

plugins {
    id("com.android.application")
}

val keystorePropertiesFile = rootProject.file("keystore.properties")
val keystoreProperties = Properties()
if (keystorePropertiesFile.isFile) {
    keystorePropertiesFile.inputStream().use { keystoreProperties.load(it) }
}

fun signingProp(propKey: String, envKey: String): String? {
    val fromFile = keystoreProperties.getProperty(propKey)?.trim()
    if (!fromFile.isNullOrEmpty()) return fromFile
    val fromEnv = System.getenv(envKey)?.trim()
    if (!fromEnv.isNullOrEmpty()) return fromEnv
    return null
}

val releaseStoreFilePath = signingProp("storeFile", "MN_ADV_ANDROID_STORE_FILE")
val releaseStorePassword = signingProp("storePassword", "MN_ADV_ANDROID_STORE_PASSWORD")
val releaseKeyAlias = signingProp("keyAlias", "MN_ADV_ANDROID_KEY_ALIAS")
val releaseKeyPassword = signingProp("keyPassword", "MN_ADV_ANDROID_KEY_PASSWORD")

val hasReleaseSigning = !releaseStoreFilePath.isNullOrEmpty() &&
    !releaseStorePassword.isNullOrEmpty() &&
    !releaseKeyAlias.isNullOrEmpty() &&
    !releaseKeyPassword.isNullOrEmpty()

val inlineAssetsForDebugApk =
    providers.gradleProperty("inlineAssetsForDebugApk").orNull == "true"

val releaseAbis = (providers.gradleProperty("androidReleaseAbis").orNull ?: "arm64-v8a")
    .split(",")
    .map { it.trim() }
    .filter { it.isNotEmpty() }

android {
    namespace = "com.example.mnadv"
    compileSdk = 36
    assetPacks += listOf(":asset_pack_runtime")

    defaultConfig {
        applicationId = "com.example.mnadv"
        minSdk = 26
        targetSdk = 36
        versionCode = 7
        versionName = "1.0.0"
    }

    if (hasReleaseSigning) {
        signingConfigs {
            create("release") {
                val resolvedStore = rootProject.file(releaseStoreFilePath!!)
                if (!resolvedStore.isFile) {
                    throw GradleException("Android release keystore not found: ${resolvedStore.absolutePath}")
                }
                storeFile = resolvedStore
                storePassword = releaseStorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
            }
        }
    } else {
        logger.warn(
            "Android release signing is not configured (missing android/keystore.properties or MN_ADV_ANDROID_* env vars). " +
                ":app:bundleRelease will produce an unsigned dry-run bundle."
        )
    }

    buildTypes {
        debug {
            ndk {
                abiFilters += listOf("arm64-v8a", "x86_64")
            }
        }
        release {
            ndk {
                abiFilters += releaseAbis
            }
            if (hasReleaseSigning) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }

    sourceSets {
        getByName("debug") {
            jniLibs.srcDirs("../../build/android-jniLibs/debug")
            if (inlineAssetsForDebugApk) {
                assets.srcDirs("../asset_pack_runtime/src/main/assets")
            }
        }
        getByName("release") {
            jniLibs.srcDirs("../../build/android-jniLibs/release")
        }
    }

    androidResources {
        noCompress += listOf("ogg", "mp3", "webp", "jpg", "wav", "mjpgpack")
    }

    packaging {
        jniLibs {
            pickFirsts += listOf("**/libc++_shared.so")
        }
    }
}

dependencies {
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("androidx.games:games-activity:4.4.0")
    implementation("com.android.billingclient:billing-ktx:8.3.0")
}
