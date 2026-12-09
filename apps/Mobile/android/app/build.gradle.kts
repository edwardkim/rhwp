import java.io.OutputStream
import java.security.DigestInputStream
import java.security.MessageDigest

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

fun sha256(file: File): String {
    val digest = MessageDigest.getInstance("SHA-256")
    DigestInputStream(file.inputStream(), digest).use { it.transferTo(OutputStream.nullOutputStream()) }
    return digest.digest().joinToString("") { "%02x".format(it) }
}

val rhwpCoreRevision = rootProject.layout.projectDirectory.file("../tool/android-native-core.rev").asFile

val verifyRhwpLibraries = tasks.register("verifyRhwpLibraries") {
    val requiredLibraries = listOf("librhwp_flutter_owner.so", "librhwp_native_ffi.so")
    val requiredFiles = rhwpAbis.flatMap { abi ->
        requiredLibraries.map { name -> rhwpNativeDirectory.resolve("$abi/$name") }
    }
    val manifests = rhwpAbis.associateWith { rhwpNativeDirectory.resolve("$it.core.sha256") }
    inputs.files(requiredFiles, manifests.values, rhwpCoreRevision)
    doLast {
        val missing = requiredFiles.filter { !it.isFile || it.length() == 0L }
        check(missing.isEmpty()) {
            "Missing RHWP libraries: ${missing.joinToString()}. " +
                "Run apps/Mobile/tool/build-android-native.sh before the Flutter build."
        }
        val revision = rhwpCoreRevision.readText().trim()
        for ((abi, manifest) in manifests) {
            val expected = listOf(revision) + requiredLibraries.map { name ->
                "${sha256(rhwpNativeDirectory.resolve("$abi/$name"))}  $name"
            }
            check(manifest.isFile && manifest.readLines() == expected) {
                "Android JNI libraries for $abi must match Native core $revision. " +
                    "Run apps/Mobile/tool/build-android-native.sh to regenerate them."
            }
        }
    }
}

tasks.named("preBuild") { dependsOn(verifyRhwpLibraries) }

flutter {
    source = "../.."
}
