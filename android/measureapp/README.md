# BYTE measurement app (test APK, not public)

*Status levels: ✅ working (really tested) · 🔧 in development (code started, untested) · 💡 planned (idea only); legend in the [README](../../README.md#status-levels).*

**Level:** ✅ working: ran on the phone C (result in `docs/measurements/`). Other phones are not measured yet.

Checks on an Android phone whether it is suitable as a BYTE coin vault:

- Features: `hardware_keystore`, StrongBox, `keystore.limited_use_key` / `single_use_key`
- One-shot key with `setMaxUsageCount(1)` (Android 12 and later) in the TEE and, if present, in StrongBox
- Read the key attestation: security level, `USAGE_COUNT_LIMIT` (tag 405) in software- or hardware-enforced, bootloader/boot state, chain
- Try a second signature and log it

Traffic light: **green** = limit proven in the chip and the second signature fails (suitable as a vault), **yellow** = fails only through Android software, **red** = no hardware keystore or Android below 12. Yellow or red: online mode only.

Build without Gradle: `sh build.sh` (aapt2, javac, d8, apksigner from the folder given in `ANDROID_TOOLS`), output `build/byte-measure.apk`.

On the phone (adb, Git Bash with `MSYS_NO_PATHCONV=1`):

 adb -s DEVICE install -r build/byte-measure.apk
 adb -s DEVICE shell am start -n org.bytenet.measure/.MeasureActivity
 adb -s DEVICE shell cat /sdcard/Android/data/org.bytenet.measure/files/measurement.json

Results per device: `docs/measurements/`.
