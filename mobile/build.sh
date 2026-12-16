#!/usr/bin/env bash
# build script for local development
# Usage: ./build.sh [--aab --store-password <pw> --key-password <kpw> [--key-alias <alias>]]

BUILD_AAB=0
STORE_PASSWORD_ARG=""
KEY_PASSWORD_ARG=""
KEY_ALIAS_ARG="release"

while [[ $# -gt 0 ]]; do
    case "$1" in
        --aab) BUILD_AAB=1; shift ;;
        --store-password) STORE_PASSWORD_ARG="$2"; shift 2 ;;
        --key-password) KEY_PASSWORD_ARG="$2"; shift 2 ;;
        --key-alias) KEY_ALIAS_ARG="$2"; shift 2 ;;
        *) echo "Unknown option: $1"; exit 1 ;;
    esac
done

if [[ $BUILD_AAB -eq 1 ]]; then
    [[ -z "$STORE_PASSWORD_ARG" ]] && { echo "Error: --store-password required with --aab"; exit 1; }
    [[ -z "$KEY_PASSWORD_ARG" ]] && { echo "Error: --key-password required with --aab"; exit 1; }
    KEYSTORE_SRC="$(cd "$(dirname "$0")/.." && pwd)/.upload/release.keystore"
    [[ ! -f "$KEYSTORE_SRC" ]] && { echo "Error: keystore not found at $KEYSTORE_SRC"; exit 1; }
fi

# extrepo enable debian_official
# [[ $(dpkg -l|grep libssl-dev|grep -c "libssl-dev") -lt 1 ]] && apt install libssl-dev squashfs-tools
# [[ $(which x|grep -c "/x") -lt 1 ]] && cargo install xbuild
[[ ! -d "$HOME/.local" ]] && mkdir -p $HOME/.local $HOME/.android $HOME/Downloads

# Install Alpine Linux dependencies for Rust toolchain
if [[ -f /etc/alpine-release ]]; then
    echo "Installing Alpine Linux dependencies for Rust..."
    apk add --no-cache libgcc gcompat build-base || true
fi

# install rust if not exists
if [[ ! -f "$HOME/.cargo/bin/rustc" ]]; then
    echo "Installing rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source $HOME/.cargo/env
    rustup default nightly
fi
source $HOME/.cargo/env

if [[ -f /etc/debian_version ]] && [[ ! -d "$HOME/.local/jdk-24.0.2/bin" ]]; then
    echo "Installing JDK 24..." # https://jdk.java.net/25/
    durl="https://download.java.net/java/GA/jdk24.0.2/fdc5d0102fe0414db21410ad5834341f/12/GPL/openjdk-24.0.2_linux-x64_bin.tar.gz"
    pushd "$HOME/Downloads"
    [[ ! -f "openjdk-24.0.2_linux-x64_bin.tar.gz" ]] && wget --directory-prefix="$HOME/Downloads" "${durl}" 2>&1 1>/dev/null
    tar -zxvf openjdk-24.0.2_linux-x64_bin.tar.gz 2>&1 1>/dev/null
    mv jdk-24.0.2/ $HOME/.local/
    popd
elif [[ -f /etc/alpine-release ]] && [[ ! $(which java) ]]; then
    echo "Installing OpenJDK 21..."
    apk add openjdk21-jdk
fi

if [[ ! -d "$HOME/.local/LLVM-20.1.8-Linux-X64/bin" ]]; then
    echo "Installing LLVM20..."
    durl="https://github.com/llvm/llvm-project/releases/download/llvmorg-20.1.8/LLVM-20.1.8-Linux-X64.tar.xz"
    pushd "$HOME/Downloads"
    [[ ! -f "LLVM-20.1.8-Linux-X64.tar.xz" ]] && wget --directory-prefix="$HOME/Downloads" "${durl}" 2>&1 1>/dev/null
    tar -xvf LLVM-20.1.8-Linux-X64.tar.xz 2>&1 1>/dev/null
    mv LLVM-20.1.8-Linux-X64 $HOME/.local/
    popd
fi

if [[ ! -d "$HOME/.android/platform-tools" ]]; then
    echo "Installing android platform-tools..."
    durl="https://dl.google.com/android/repository/platform-tools-latest-linux.zip"
    pushd "$HOME/Downloads"
    [[ ! -f "platform-tools-latest-linux.zip" ]] && wget --directory-prefix="$HOME/Downloads" "${durl}" 2>&1 1>/dev/null
    unzip platform-tools-latest-linux.zip 2>&1 1>/dev/null
    mv platform-tools $HOME/.android
    popd
fi

if [[ ! -d "$HOME/.local/kotlinc/bin" ]]; then
    echo "Installing android kotlin compiler..."
    durl="https://github.com/JetBrains/kotlin/releases/download/v2.5.0/kotlin-compiler-2.5.0.zip"
    pushd "$HOME/Downloads"
    [[ ! -f "kotlin-compiler-2.5.0.zip" ]] && wget --directory-prefix="$HOME/Downloads" "${durl}" 2>&1 1>/dev/null
    unzip kotlin-compiler-2.5.0.zip 2>&1 1>/dev/null
    mv kotlinc $HOME/.local/
    popd
fi

if [[ ! -d "$HOME/.local/kotlin-native-prebuilt-linux-x86_64-2.5.0/bin" ]]; then
    echo "Installing android kotlin native..."
    durl="https://github.com/JetBrains/kotlin/releases/download/v2.5.0/kotlin-native-prebuilt-linux-x86_64-2.5.0.tar.gz"
    pushd "$HOME/Downloads"
    [[ ! -f "kotlin-native-prebuilt-linux-x86_64-2.5.0.tar.gz" ]] && wget --directory-prefix="$HOME/Downloads" "${durl}" 2>&1 1>/dev/null
    tar -zxvf kotlin-native-prebuilt-linux-x86_64-2.5.0.tar.gz 2>&1 1>/dev/null
    mv kotlin-native-prebuilt-linux-x86_64-2.5.0 $HOME/.local
    popd
fi

if [[ ! -d "$HOME/.local/gradle-9.9.4" ]]; then
    echo "Installing android gradle..."
    durl="https://services.gradle.org/distributions/gradle-9.9.4-bin.zip"
    pushd "$HOME/Downloads"
    [[ ! -f "gradle-9.9.4-bin.zip" ]] && wget --directory-prefix="$HOME/Downloads" "${durl}" 2>&1 1>/dev/null
    unzip gradle-9.9.4-bin.zip 2>&1 1>/dev/null
    mv gradle-9.9.4 $HOME/.local
    popd
fi

if [[ ! -d "$HOME/.android/cmdline-tools/latest" ]]; then
    echo "Installing android cmdline-tools..."
    durl="https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip"
    pushd "$HOME/Downloads"
    if [[ ! -f "commandlinetools-linux-11076708_latest.zip" ]]; then
        wget --directory-prefix="$HOME/Downloads" "${durl}" 2>&1 1>/dev/null || {
            echo "Warning: Failed to download cmdline-tools. Skipping..."
            popd
            sleep 0
        }
    fi
    if [[ -f "commandlinetools-linux-11076708_latest.zip" ]]; then
        unzip commandlinetools-linux-11076708_latest.zip 2>&1 1>/dev/null
        mkdir -p $HOME/.android/cmdline-tools
        mv cmdline-tools $HOME/.android/cmdline-tools/latest
    fi
    popd
fi

if [[ ! -d "$HOME/.android/ndk/android-ndk-r30" ]]; then
    echo "Installing android ndk..."
    durl="https://dl.google.com/android/repository/android-ndk-r30-linux.zip"
    pushd "$HOME/Downloads"
    [[ ! -f "android-ndk-r30-linux.zip" ]] && wget --directory-prefix="$HOME/Downloads" "${durl}" 2>&1 1>/dev/null
    unzip android-ndk-r30-linux.zip 2>&1 1>/dev/null
    mkdir -p $HOME/.android/ndk
    mv android-ndk-r30 $HOME/.android/ndk
    popd
fi

# if latest folder name in $HOME/.android/ndk is not equal to $HOME/.cache/x/Android.ndk/latest contents
# if [[ $(cat $HOME/.cache/x/Android.ndk/latest) != "android-ndk-r30" ]]; then
#     bash android.ndk.sh
# fi

# ```
# warning: ring@0.17.14: Compiler family detection failed due to error: ToolNotFound: failed to find tool "/root/.android/ndk/android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/bin/clang": No such file or directory (os error 2)
# warning: ring@0.17.14: Compiler family detection failed due to error: ToolNotFound: failed to find tool "/root/.android/ndk/android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/bin/clang": No such file or directory (os error 2)
# error: failed to run custom build command for `ring v0.17.14`
# ```
# apk add gcompat

[[ -d "$HOME/.local/jdk-24.0.2" ]] && export PATH=$PATH:$HOME/.local/jdk-24.0.2/bin
export PATH=$PATH:$HOME/.local/LLVM-20.1.8-Linux-X64/bin
export PATH=$PATH:$HOME/.android/platform-tools
export PATH=$PATH:$HOME/.local/kotlin-native-prebuilt-linux-x86_64-2.5.0/bin
export PATH=$PATH:$HOME/.local/kotlinc/bin
export PATH=$PATH:$HOME/.local/gradle-9.9.4/bin
export PATH=$PATH:$HOME/.android/cmdline-tools/latest/bin

if [[ -d "$HOME/.local/jdk-24.0.2" ]]; then
    export JAVA_HOME=$HOME/.local/jdk-24.0.2
elif [[ -f /etc/alpine-release ]]; then
    # Set JAVA_HOME for Alpine's OpenJDK installation
    export JAVA_HOME=/usr/lib/jvm/java-21-openjdk
fi
export ANDROID_HOME=$HOME/.android
export ANDROID_NDK_HOME=$HOME/.android/ndk/android-ndk-r30
export NDK_HOME=$HOME/.android/ndk/android-ndk-r30/
export ANDROID_NDK_ROOT=$HOME/.android/ndk/android-ndk-r30
export LIBCLANG_PATH=$HOME/.android/ndk/android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/lib
export PATH=$PATH:$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin
export ANDROID_CMDLINE_TOOLS=$HOME/.android/cmdline-tools/latest/bin
export ANDROID_TOOLS=$HOME/.android/tools/bin
export ANDROID_PLATFORM_TOOLS=$HOME/.android/platform-tools

# Create .bashrc if it doesn't exist
touch $HOME/.bashrc

[[ $(grep -c "jdk-24.0.2" $HOME/.bashrc) -lt 1 ]] && echo "export PATH=\$PATH:\$HOME/.local/jdk-24.0.2/bin" >> $HOME/.bashrc
[[ $(grep -c "LLVM-20.1.8-Linux-X64" $HOME/.bashrc) -lt 1 ]] && echo "export PATH=\$PATH:\$HOME/.local/LLVM-20.1.8-Linux-X64/bin" >> $HOME/.bashrc
[[ $(grep -c "platform-tools" $HOME/.bashrc) -lt 1 ]] && echo "export PATH=\$PATH:\$HOME/.android/platform-tools" >> $HOME/.bashrc
[[ $(grep -c "kotlin-native-prebuilt-linux-x86_64-2.5.0" $HOME/.bashrc) -lt 1 ]] && echo "export PATH=\$PATH:\$HOME/.local/kotlin-native-prebuilt-linux-x86_64-2.5.0/bin" >> $HOME/.bashrc
[[ $(grep -c "kotlinc" $HOME/.bashrc) -lt 1 ]] && echo "export PATH=\$PATH:\$HOME/.local/kotlinc/bin" >> $HOME/.bashrc
[[ $(grep -c "gradle-9.9.4" $HOME/.bashrc) -lt 1 ]] && echo "export PATH=\$PATH:\$HOME/.local/gradle-9.9.4/bin" >> $HOME/.bashrc

# Ensure Android SDK directory structure exists
mkdir -p $HOME/.android/licenses

# Setup local.properties with SDK location
echo "sdk.dir=$HOME/.android" > local.properties

# Install required SDK packages and accept licenses
if [[ -x "$HOME/.android/cmdline-tools/latest/bin/sdkmanager" ]]; then
    echo "Installing Android SDK packages..."
    # Install SDK components
    yes | $HOME/.android/cmdline-tools/latest/bin/sdkmanager --sdk_root=$HOME/.android "platform-tools" "platforms;android-36" "build-tools;36.0.0"
    # Accept all licenses
    yes | $HOME/.android/cmdline-tools/latest/bin/sdkmanager --sdk_root=$HOME/.android --licenses
    echo "Android SDK setup complete."
else
    echo "Warning: sdkmanager not found. SDK packages may not be installed."
fi

# https://github.com/aws/aws-lc-rs/blob/main/aws-lc-rs/README.md#Build
# russh -> cmake  >> apt install cmake

export CC_aarch64_unknown_linux_musl=clang
export AR_aarch64_unknown_linux_musl=llvm-ar
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-Clink-self-contained=yes -Clinker=rust-lld"

# copy keystore to release dir
if [[ -d "$HOME/.projects/release.keystore" ]]; then
    cp -r $HOME/.projects/release.keystore ./app/
fi

rustup target add armv7-linux-androideabi
rustup target add aarch64-linux-android
rustup target add i686-linux-android
rustup target add x86_64-linux-android
cargo install cargo-ndk

GIT_DESCRIBE=$(git describe --tags --long --match "v*" 2>/dev/null || echo "v0.0.0-0-g0000000")
GIT_TAG=$(echo "$GIT_DESCRIBE" | sed 's/-[0-9]*-g[0-9a-f]*$//')
GIT_COMMITS=$(echo "$GIT_DESCRIBE" | sed 's/.*-\([0-9]*\)-g[0-9a-f]*$/\1/')
GIT_HASH=$(git rev-parse --short=7 HEAD 2>/dev/null || echo "0000000")
export APPLICATION_VERSION_CODE=$(git rev-list --count HEAD 2>/dev/null || echo "0")
export APPLICATION_VERSION_NAME="${GIT_TAG}-${GIT_COMMITS}-${GIT_HASH}"

export RUSTFLAGS="-Zlocation-detail=none -Zfmt-debug=none"
# NDK r26+ requires versioned target triples in sys/cdefs.h; bindgen doesn't add them automatically
export BINDGEN_EXTRA_CLANG_ARGS_aarch64_linux_android="--target=aarch64-linux-android24"
export BINDGEN_EXTRA_CLANG_ARGS_armv7_linux_androideabi="--target=armv7a-linux-androideabi24"
export BINDGEN_EXTRA_CLANG_ARGS_i686_linux_android="--target=i686-linux-android24"
export BINDGEN_EXTRA_CLANG_ARGS_x86_64_linux_android="--target=x86_64-linux-android24"
# Build arm64-v8a first to prioritize 64-bit on compatible devices
cargo ndk -t arm64-v8a -o app/src/main/jniLibs/ build --release --lib || {
    echo "Error: cargo ndk build failed for arm64-v8a"
    exit 1
}

# Copy libc++_shared.so from NDK to jniLibs for DuckDB C++ support
echo "Copying libc++_shared.so from NDK..."
cp "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/sysroot/usr/lib/aarch64-linux-android/libc++_shared.so" \
   app/src/main/jniLibs/arm64-v8a/ || echo "Warning: Failed to copy libc++_shared.so for arm64-v8a"

# Run additional targets only in GitHub Actions workflow
if [[ -n "${GITHUB_ACTIONS}" ]] || [[ -n "${CI}" ]]; then
    echo "Running additional architecture builds for CI..."
    cargo ndk -t armeabi-v7a -o app/src/main/jniLibs/ build --release --lib || {
        echo "Error: cargo ndk build failed for armeabi-v7a"
        exit 1
    }
    cargo ndk -t x86 -o app/src/main/jniLibs/ build --release --lib || {
        echo "Error: cargo ndk build failed for x86"
        exit 1
    }
    cargo ndk -t x86_64 -o app/src/main/jniLibs/ build --release --lib || {
        echo "Error: cargo ndk build failed for x86_64"
        exit 1
    }
fi

if [[ $BUILD_AAB -eq 1 ]]; then
    echo "Setting up keystore for AAB signing..."
    cp "$KEYSTORE_SRC" ./app/release.keystore
    echo "storePassword=${STORE_PASSWORD_ARG}" > ./app/keystore.properties
    echo "keyPassword=${KEY_PASSWORD_ARG}" >> ./app/keystore.properties
    echo "keyAlias=${KEY_ALIAS_ARG}" >> ./app/keystore.properties
    echo "storeFile=release.keystore" >> ./app/keystore.properties
elif [[ ! -f "./app/keystore.properties" && ! -f "./app/release.keystore" && -n ${KEYSTORE_BASE64} ]]; then
    echo "storePassword=${STORE_PASSWORD}" > ./app/keystore.properties
    echo "keyPassword=${KEY_PASSWORD}" >> ./app/keystore.properties
    echo "keyAlias=${KEY_ALIAS}" >> ./app/keystore.properties
    echo "storeFile=release.keystore" >> ./app/keystore.properties
    echo "${KEYSTORE_BASE64}" | base64 -d > ./app/release.keystore
    echo "${STORE_PASSWORD}" | keytool -list -v -keystore ./app/release.keystore
fi

# generate keystore.properties file
# Disable C2 compiler to avoid SIGILL in QEMU/Alpine
export JAVA_OPTS="-XX:TieredStopAtLevel=1 -Xmx2g"
ANDROID_SPLIT_BUILD=1 ./gradlew build
# ANDROID_SPLIT_BUILD=1 ./gradlew bundleDebug
if [[ $BUILD_AAB -eq 1 ]] || [[ -n "${GITHUB_ACTIONS}" ]] || [[ -n "${CI}" ]]; then
    ANDROID_SPLIT_BUILD=1 ./gradlew bundleRelease
fi

# adb commands
# adb devices
# adb install app/bulid/outputs/apk/release/app-release.apk
# adb uninstall app.dure.installer
# adb shell am start -n app.dure.installer/.MainActivity

# logcat commands
# adb logcat -c
# adb logcat -v time -s *:V > fullcat.log
# adb logcat -s dure > uadcat.log
