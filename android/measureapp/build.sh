#!/bin/sh
# Builds the test APK without Gradle (aapt2, javac, d8, apksigner). Output: build/byte-measure.apk
set -e
W="${ANDROID_TOOLS:?set ANDROID_TOOLS to the folder holding jdk-17, sdk/build-tools and sdk/platforms}"
export JAVA_HOME="$W/jdk-17.0.20.1+1"; export PATH="$JAVA_HOME/bin:$PATH"
cd "$(dirname "$0")"
BT=$W/sdk/build-tools/35.0.0
JAR=$W/sdk/platforms/android-34/android.jar
JDK="$W/jdk-17.0.20.1+1/bin"
rm -rf build && mkdir -p build/classes build/dex
"$BT/aapt2.exe" link -o build/raw.apk --manifest AndroidManifest.xml -I "$JAR"
"$JDK/javac.exe" -source 8 -target 8 -bootclasspath "$JAR" -encoding UTF-8 -nowarn -d build/classes $(find src -name '*.java')
"$BT/d8.bat" --lib "$JAR" --min-api 23 --output build/dex $(find build/classes -name '*.class')
cp build/raw.apk build/unsigned.apk
(cd build/dex && "$JDK/jar.exe" uf ../unsigned.apk classes.dex)
"$BT/zipalign.exe" -f 4 build/unsigned.apk build/aligned.apk
"$BT/apksigner.bat" sign --ks "$HOME/.android/debug.keystore" --ks-pass pass:android --out build/byte-measure.apk build/aligned.apk
echo "done: build/byte-measure.apk"
