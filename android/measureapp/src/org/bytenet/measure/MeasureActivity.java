package org.bytenet.measure;

import android.app.Activity;
import android.content.pm.FeatureInfo;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyInfo;
import android.security.keystore.KeyProperties;
import android.view.Gravity;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import java.security.KeyFactory;
import java.security.KeyPairGenerator;
import java.security.KeyStore;
import java.security.MessageDigest;
import java.security.PrivateKey;
import java.security.Signature;
import java.security.cert.Certificate;
import java.security.cert.X509Certificate;
import java.security.spec.ECGenParameterSpec;
import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;

/**
 * BYTE measurement: is this phone suitable as a coin vault?
 * Checks hardware keystore/StrongBox, creates one-shot keys (maxUsageCount=1),
 * reads the key attestation and tries a second signature.
 * Result shown large on screen and as JSON in files/measurement.json.
 */
public class MeasureActivity extends Activity {

    static final String ATTEST_OID = "1.3.6.1.4.1.11129.2.1.17";
    static final int TAG_USAGE_COUNT_LIMIT = 405;
    static final int TAG_ROOT_OF_TRUST = 704;
    static final int TAG_ATTESTATION_APPLICATION_ID = 709;

    TextView light;
    TextView details;

    @Override
    protected void onCreate(Bundle b) {
        super.onCreate(b);
        LinearLayout l = new LinearLayout(this);
        l.setOrientation(LinearLayout.VERTICAL);
        light = new TextView(this);
        light.setTextSize(30);
        light.setGravity(Gravity.CENTER);
        light.setPadding(30, 120, 30, 120);
        light.setTextColor(Color.BLACK);
        light.setBackgroundColor(Color.LTGRAY);
        light.setText("Measuring …");
        details = new TextView(this);
        details.setTextSize(15);
        details.setPadding(30, 30, 30, 30);
        l.addView(light);
        l.addView(details);
        ScrollView s = new ScrollView(this);
        s.addView(l);
        setContentView(s);
        new Thread(new Runnable() { public void run() { measure(); } }).start();
    }

    void measure() {
        JSONObject r = new JSONObject();
        StringBuilder txt = new StringBuilder();
        try {
            r.put("time", new SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ssZ", Locale.ROOT).format(new Date()));
            r.put("manufacturer", Build.MANUFACTURER);
            r.put("model", Build.MODEL);
            r.put("device", Build.DEVICE);
            r.put("android", Build.VERSION.RELEASE);
            r.put("sdk", Build.VERSION.SDK_INT);
            r.put("security_patch", Build.VERSION.SECURITY_PATCH);

            PackageManager pm = getPackageManager();
            JSONObject f = new JSONObject();
            f.put("hardware_keystore", featureVersion(pm, "android.hardware.hardware_keystore"));
            f.put("strongbox_keystore", featureVersion(pm, "android.hardware.strongbox_keystore"));
            f.put("limited_use_key", pm.hasSystemFeature("android.hardware.keystore.limited_use_key"));
            f.put("single_use_key", pm.hasSystemFeature("android.hardware.keystore.single_use_key"));
            r.put("features", f);
            boolean strongbox = f.getInt("strongbox_keystore") >= 0;

            JSONArray attempts = new JSONArray();
            attempts.put(attempt(false));
            if (strongbox) attempts.put(attempt(true));
            r.put("attempts", attempts);

            // Rating: green only if an attempt shows the one-shot key in hardware
            String level = "red";
            String reason = "No hardware keystore or Android below 12: online mode only.";
            for (int i = 0; i < attempts.length(); i++) {
                JSONObject v = attempts.getJSONObject(i);
                if (!v.optBoolean("created")) continue;
                boolean hwLimit = v.optBoolean("usage_limit_hardware");
                boolean secondFails = v.optBoolean("second_signature_fails");
                boolean hwAttest = v.optInt("attest_security_level", 0) > 0;
                if (hwLimit && secondFails && hwAttest) {
                    level = "green";
                    reason = "One-shot key is enforced in the chip (" + v.optString("location") + "): suitable as a BYTE vault.";
                    break;
                }
                if (secondFails && !level.equals("green")) {
                    level = "yellow";
                    reason = "Second signature fails, but only the Android software enforces the limit, "
                            + "not the chip: online mode only.";
                }
            }
            r.put("level", level);
            r.put("reason", reason);

            txt.append(Build.MANUFACTURER).append(" ").append(Build.MODEL)
               .append(", Android ").append(Build.VERSION.RELEASE).append(" (SDK ").append(Build.VERSION.SDK_INT).append(")\n\n")
               .append("Features: ").append(f.toString(1)).append("\n\n");
            for (int i = 0; i < attempts.length(); i++) txt.append(attempts.getJSONObject(i).toString(1)).append("\n\n");

            File out = new File(getExternalFilesDir(null), "measurement.json");
            try (FileOutputStream o = new FileOutputStream(out)) {
                o.write(r.toString(2).getBytes(StandardCharsets.UTF_8));
            }
            txt.append("Saved: ").append(out.getAbsolutePath());
            show(level, reason, txt.toString());
        } catch (Throwable t) {
            show("red", "Measurement aborted: " + t, txt.toString());
        }
    }

    int featureVersion(PackageManager pm, String name) {
        for (FeatureInfo fi : pm.getSystemAvailableFeatures()) {
            if (name.equals(fi.name)) return fi.version;
        }
        return -1;
    }

    JSONObject attempt(boolean strongbox) throws Exception {
        JSONObject v = new JSONObject();
        v.put("location", strongbox ? "StrongBox" : "TEE");
        String alias = "byte-measure-" + (strongbox ? "sb" : "tee") + "-" + System.currentTimeMillis();
        if (Build.VERSION.SDK_INT < 31) {
            v.put("created", false);
            v.put("error", "setMaxUsageCount needs Android 12 (API 31)");
            return v;
        }
        KeyStore ks = KeyStore.getInstance("AndroidKeyStore");
        ks.load(null);
        try {
            KeyGenParameterSpec.Builder sb = new KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_SIGN)
                    .setAlgorithmParameterSpec(new ECGenParameterSpec("secp256r1"))
                    .setDigests(KeyProperties.DIGEST_SHA256)
                    .setMaxUsageCount(1)
                    .setAttestationChallenge("BYTE-coin".getBytes(StandardCharsets.UTF_8));
            if (strongbox) sb.setIsStrongBoxBacked(true);
            KeyPairGenerator g = KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, "AndroidKeyStore");
            g.initialize(sb.build());
            g.generateKeyPair();
            v.put("created", true);
        } catch (Throwable t) {
            v.put("created", false);
            v.put("error", t.toString());
            return v;
        }

        PrivateKey pk = (PrivateKey) ks.getKey(alias, null);
        KeyInfo ki = KeyFactory.getInstance(pk.getAlgorithm(), "AndroidKeyStore").getKeySpec(pk, KeyInfo.class);
        v.put("keyinfo_security_level", levelName(ki.getSecurityLevel()));
        v.put("keyinfo_remaining_uses", ki.getRemainingUsageCount());

        // Read the attestation
        Certificate[] chain = ks.getCertificateChain(alias);
        v.put("chain_length", chain == null ? 0 : chain.length);
        if (chain != null && chain.length > 0) {
            JSONArray subj = new JSONArray();
            for (Certificate c : chain) subj.put(((X509Certificate) c).getSubjectX500Principal().getName());
            v.put("chain", subj);
            boolean chainOk = true;
            for (int i = 0; i + 1 < chain.length; i++) {
                try { chain[i].verify(chain[i + 1].getPublicKey()); } catch (Throwable t) { chainOk = false; }
            }
            v.put("chain_signatures_ok", chainOk);
            byte[] root = chain[chain.length - 1].getPublicKey().getEncoded();
            v.put("root_pubkey_sha256", hex(MessageDigest.getInstance("SHA-256").digest(root)));
            byte[] ext = ((X509Certificate) chain[0]).getExtensionValue(ATTEST_OID);
            if (ext == null) {
                v.put("attestation", "missing");
            } else {
                readAttestation(ext, v);
            }
        }

        // First and second signature
        byte[] data = "BYTE receipt".getBytes(StandardCharsets.UTF_8);
        v.put("first_signature", sign(pk, data));
        String second = sign(pk, data);
        v.put("second_signature", second);
        v.put("second_signature_fails", !second.equals("ok"));
        try { ks.deleteEntry(alias); } catch (Throwable ignored) { }
        return v;
    }

    String sign(PrivateKey pk, byte[] data) {
        try {
            Signature s = Signature.getInstance("SHA256withECDSA");
            s.initSign(pk);
            s.update(data);
            s.sign();
            return "ok";
        } catch (Throwable t) {
            return "refused: " + t;
        }
    }

    static String levelName(int s) {
        switch (s) {
            case 0: return "Software";
            case 1: return "TEE";
            case 2: return "StrongBox";
            default: return "other(" + s + ")";
        }
    }

    // ---- Key attestation (KeyDescription, DER) ----

    void readAttestation(byte[] extOctet, JSONObject v) throws Exception {
        Der outer = Der.read(extOctet, 0);           // OCTET STRING around the extension
        Der kd = Der.read(outer.content(), 0);        // KeyDescription SEQUENCE
        java.util.List<Der> f = kd.children();
        v.put("attest_version", f.get(0).number());
        v.put("attest_security_level", f.get(1).number());
        v.put("attest_security_level_name", levelName((int) f.get(1).number()));
        v.put("keymint_version", f.get(2).number());
        v.put("keymint_security_level_name", levelName((int) f.get(3).number()));
        Der sw = f.get(6), hw = f.get(7);
        Long swLimit = tagNumber(sw, TAG_USAGE_COUNT_LIMIT);
        Long hwLimit = tagNumber(hw, TAG_USAGE_COUNT_LIMIT);
        v.put("usage_limit_software", swLimit == null ? JSONObject.NULL : swLimit);
        v.put("usage_limit_hardware_value", hwLimit == null ? JSONObject.NULL : hwLimit);
        v.put("usage_limit_hardware", hwLimit != null && hwLimit == 1);
        Der rot = tag(hw, TAG_ROOT_OF_TRUST);
        if (rot != null) {
            java.util.List<Der> r = rot.children().get(0).children();
            v.put("bootloader_locked", r.get(1).content()[0] != 0);
            int st = (int) r.get(2).number();
            v.put("boot_state", st == 0 ? "Verified" : st == 1 ? "SelfSigned" : st == 2 ? "Unverified" : "Failed");
        }
        v.put("app_id_in_attestation", tag(sw, TAG_ATTESTATION_APPLICATION_ID) != null
                || tag(hw, TAG_ATTESTATION_APPLICATION_ID) != null);
    }

    static Der tag(Der list, int number) {
        for (Der d : list.children()) if (d.tagClass == 2 && d.tagNumber == number) return d;
        return null;
    }

    static Long tagNumber(Der list, int number) {
        Der d = tag(list, number);
        if (d == null) return null;
        return d.children().get(0).number();
    }

    static String hex(byte[] b) {
        StringBuilder s = new StringBuilder();
        for (byte x : b) s.append(String.format("%02x", x));
        return s.toString();
    }

    void show(final String level, final String reason, final String text) {
        runOnUiThread(new Runnable() { public void run() {
            int color = level.equals("green") ? Color.rgb(60, 200, 90)
                    : level.equals("yellow") ? Color.rgb(250, 210, 50) : Color.rgb(235, 80, 70);
            light.setBackgroundColor(color);
            String title = level.equals("green") ? "GREEN\nSuitable as a BYTE vault"
                    : level.equals("yellow") ? "YELLOW\nOnline mode only" : "RED\nOnline mode only";
            light.setText(title + "\n\n" + reason);
            details.setText(text);
        } });
    }

    /** Minimal DER reader for the attestation extension. */
    static final class Der {
        int tagClass, tagNumber;
        boolean constructed;
        byte[] buffer;
        int start, length, end;

        static Der read(byte[] p, int pos) {
            Der d = new Der();
            d.buffer = p;
            int b = p[pos++] & 0xff;
            d.tagClass = b >> 6;
            d.constructed = (b & 0x20) != 0;
            int n = b & 0x1f;
            if (n == 0x1f) {
                n = 0;
                int x;
                do { x = p[pos++] & 0xff; n = (n << 7) | (x & 0x7f); } while ((x & 0x80) != 0);
            }
            d.tagNumber = n;
            int len = p[pos++] & 0xff;
            if ((len & 0x80) != 0) {
                int k = len & 0x7f;
                len = 0;
                for (int i = 0; i < k; i++) len = (len << 8) | (p[pos++] & 0xff);
            }
            d.start = pos;
            d.length = len;
            d.end = pos + len;
            return d;
        }

        byte[] content() {
            byte[] r = new byte[length];
            System.arraycopy(buffer, start, r, 0, length);
            return r;
        }

        java.util.List<Der> children() {
            java.util.List<Der> l = new java.util.ArrayList<>();
            int pos = start;
            while (pos < end) {
                Der k = read(buffer, pos);
                l.add(k);
                pos = k.end;
            }
            return l;
        }

        long number() {
            long v = 0;
            for (int i = 0; i < length; i++) v = (v << 8) | (buffer[start + i] & 0xff);
            if (length > 0 && (buffer[start] & 0x80) != 0) v -= 1L << (8 * length);
            return v;
        }
    }
}
