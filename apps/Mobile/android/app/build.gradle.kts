plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("dev.flutter.flutter-gradle-plugin")
}

val supportedAbis = mapOf("android-arm64" to "arm64-v8a", "android-x64" to "x86_64")
val flutterTargets = providers.gradleProperty("target-platform")
    .orElse("android-arm64,android-x64").get().split(',')
val rhwpAbis = flutterTargets.mapNotNull(supportedAbis::get).toSet()
require(rhwpAbis.isNotEmpty()) { "RHWP Mobile supports Android arm64 and x86_64." }

val rhwpNativeDirectory = providers.environmentVariable("RHWP_ANDROID_JNI_LIBS")
    .map { file(it) }
    .getOrElse(rootProject.layout.projectDirectory.dir("../build/android-native/jniLibs").asFile)

android {
    namespace = "kr.rhwp.mobile"
    compileSdk = flutter.compileSdkVersion
    ndkVersion = "30.0.16248370"

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    defaultConfig {
        applicationId = "kr.rhwp.mobile"
        minSdk = maxOf(flutter.minSdkVersion, 26)
        targetSdk = flutter.targetSdkVersion
        versionCode = flutter.versionCode
        versionName = flutter.versionName
        ndk.abiFilters += rhwpAbis
    }

    sourceSets.named("main") {
        jniLibs.setSrcDirs(listOf(rhwpNativeDirectory))
    }
}

val verifyRhwpLibraries = tasks.register("verifyRhwpLibraries") {
    val requiredLibraries = listOf("librhwp_flutter_owner.so", "librhwp_native_ffi.so")
    val requiredFiles = rhwpAbis.flatMap { abi ->
        requiredLibraries.map { name -> rhwpNativeDirectory.resolve("$abi/$name") }
    }
    inputs.files(requiredFiles)
    doLast {
        val missing = requiredFiles.filter { !it.isFile || it.length() == 0L }
        check(missing.isEmpty()) {
            "Missing RHWP libraries: ${missing.joinToString()}. " +
                "Run apps/Mobile/tool/build-android-native.sh before the Flutter build."
        }
    }
}

tasks.named("preBuild") { dependsOn(verifyRhwpLibraries) }

flutter {
    source = "../.."
}
