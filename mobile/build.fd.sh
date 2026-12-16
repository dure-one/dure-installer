#!/usr/bin/env bash
# build.fd.sh - build script for fdroid system (dure-installer)
# gitlab-runner  registry.gitlab.com/fdroid/fdroidserver:buildserver-bookworm

[[ ! -d "$HOME/.local" ]] && mkdir -p $HOME/.local $HOME/.android $HOME/Downloads

if [[ ! -d "$HOME/.local/jdk-24.0.2/bin" ]]; then
    echo "Installing JDK 24..."
    durl="https://download.java.net/java/GA/jdk24.0.2/fdc5d0102fe0414db21410ad5834341f/12/GPL/openjdk-24.0.2_linux-x64_bin.tar.gz"
    pushd "$HOME/Downloads"
    [[ ! -f "openjdk-24.0.2_linux-x64_bin.tar.gz" ]] && wget --directory-prefix="$HOME/Downloads" "${durl}" 2>&1 1>/dev/null
    tar -zxvf openjdk-24.0.2_linux-x64_bin.tar.gz 2>&1 1>/dev/null
    mv jdk-24.0.2/ $HOME/.local/
    popd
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

export PATH=$PATH:$HOME/.local/jdk-24.0.2/bin
export PATH=$PATH:$HOME/.local/LLVM-20.1.8-Linux-X64/bin
export PATH=$PATH:$HOME/.android/platform-tools
export PATH=$PATH:$HOME/.local/kotlin-native-prebuilt-linux-x86_64-2.5.0/bin
export PATH=$PATH:$HOME/.local/kotlinc/bin
export PATH=$PATH:$HOME/.local/gradle-9.9.4/bin

export JAVA_HOME=$HOME/.local/jdk-24.0.2
export ANDROID_HOME=$HOME/.android
export ANDROID_NDK_HOME=$HOME/.android/ndk/android-ndk-r30
export NDK_HOME=$HOME/.android/ndk/android-ndk-r30/
export ANDROID_NDK_ROOT=$HOME/.android/ndk/android-ndk-r30
export LIBCLANG_PATH=$HOME/.android/ndk/android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/lib
export PATH=$PATH:$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin
export ANDROID_PLATFORM_TOOLS=$HOME/.android/platform-tools

[[ $(grep -c "jdk-24.0.2" $HOME/.bashrc) -lt 1 ]] && echo "export PATH=\$PATH:\$HOME/.local/jdk-24.0.2/bin" >> $HOME/.bashrc
[[ $(grep -c "LLVM-20.1.8-Linux-X64" $HOME/.bashrc) -lt 1 ]] && echo "export PATH=\$PATH:\$HOME/.local/LLVM-20.1.8-Linux-X64/bin" >> $HOME/.bashrc
[[ $(grep -c "platform-tools" $HOME/.bashrc) -lt 1 ]] && echo "export PATH=\$PATH:\$HOME/.android/platform-tools" >> $HOME/.bashrc
[[ $(grep -c "kotlin-native-prebuilt-linux-x86_64-2.5.0" $HOME/.bashrc) -lt 1 ]] && echo "export PATH=\$PATH:\$HOME/.local/kotlin-native-prebuilt-linux-x86_64-2.5.0/bin" >> $HOME/.bashrc
[[ $(grep -c "kotlinc" $HOME/.bashrc) -lt 1 ]] && echo "export PATH=\$PATH:\$HOME/.local/kotlinc/bin" >> $HOME/.bashrc
[[ $(grep -c "gradle-9.9.4" $HOME/.bashrc) -lt 1 ]] && echo "export PATH=\$PATH:\$HOME/.local/gradle-9.9.4/bin" >> $HOME/.bashrc

export CC_aarch64_unknown_linux_musl=clang
export AR_aarch64_unknown_linux_musl=llvm-ar
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-Clink-self-contained=yes -Clinker=rust-lld"

# copy keystore from .upload if present
if [[ -f "../.upload/release.keystore" ]]; then
    cp ../.upload/release.keystore ./app/
fi

rustup target add armv7-linux-androideabi
rustup target add aarch64-linux-android
rustup target add i686-linux-android
rustup target add x86_64-linux-android
cargo install cargo-ndk

timestamp=$(date +%y%m%d%H%M)
export APPLICATION_VERSION_CODE=${timestamp:0:-1}
export APPLICATION_VERSION_NAME=$(grep -m1 "^version = " ../Cargo.toml | cut -d' ' -f3 | tr -d '"')

export RUSTFLAGS="-Zlocation-detail=none -Zfmt-debug=none"
export BINDGEN_EXTRA_CLANG_ARGS_aarch64_linux_android="--target=aarch64-linux-android24"
export BINDGEN_EXTRA_CLANG_ARGS_armv7_linux_androideabi="--target=armv7a-linux-androideabi24"
export BINDGEN_EXTRA_CLANG_ARGS_i686_linux_android="--target=i686-linux-android24"
export BINDGEN_EXTRA_CLANG_ARGS_x86_64_linux_android="--target=x86_64-linux-android24"

cargo ndk -t armeabi-v7a -o app/src/main/jniLibs/ build --release --lib
cargo ndk -t arm64-v8a -o app/src/main/jniLibs/ build --release --lib
cargo ndk -t x86 -o app/src/main/jniLibs/ build --release --lib
cargo ndk -t x86_64 -o app/src/main/jniLibs/ build --release --lib
gradle build
gradle assembleRelease

# adb commands
# adb devices
# adb install app/bulid/outputs/apk/release/app-release.apk
# adb uninstall app.dure.installer
# adb shell am start -n app.dure.installer/.MainActivity

# logcat commands
# adb logcat -c
# adb logcat -v time -s *:V > fullcat.log
# adb logcat -s dure > uadcat.log
