# BYTE offline: what the built-in chips can do (2026-12-10)

*Reference page, not a feature: no status level applies. Features are listed with their level (working, in development or planned) in the README.*

Task: check whether BYTE can be made secure offline using only what already ships in ordinary phones and PCs. No extra hardware, no contract with mobile carriers (addendum). This is research plus one measurement on a phone C. Nothing was bought, nothing published, nobody contacted.

It builds on the internal feasibility report on chip receipts. Its sources are not repeated here.

## In short

- **An ordinary app can enforce single issuance offline in only one way:** Android single-use keys (`setMaxUsageCount(1)`) that the chip itself enforces. An app cannot run a balance and a counter inside the chip, on any platform. A single-use key replaces that if every coin has its own key (section 2).
- **That does not reach far.** The phone C (Android 14, launched with Android 12) reports no single-use key in hardware. iPhones, Windows PCs and feature phones cannot do it at all.
- **The gap remains.** Leaked manufacturer keys and chip vulnerabilities make counterfeit coins possible. Offline, the recipient cannot see revocation lists. Without amount limits, the damage per vulnerability is unbounded.
- **A SIM as the chip is ruled out:** only the mobile carrier may load applets there and grant an app access (section 6).

## 1. What each platform offers

| Building block | What an app may do | Single issuance enforceable offline? | Evidence |
|---|---|---|---|
| Android Keystore, single-use keys (`setMaxUsageCount`, KeyMint from Android 12) | create a key that is dead after n signatures | **Yes**, if the device reports `android.hardware.keystore.single_use_key` or `limited_use_key`. Without these features only the operating system counts, and root resets the counter. | feasibility report 1.1; AOSP commit [cd6c58ac](https://gitlab.e.foundation/e/os/android_frameworks_base/-/commit/cd6c58acd83c7a77783258f65dc99a0455e290d2) |
| Android rollback protection (`ROLLBACK_RESISTANCE`, RPMB) | a key that never works again after deletion | only together with a single-use key. RPMB is small, and the device may refuse new keys when storage is full. | [KeyMint functions](https://source.android.com/docs/security/features/keystore/implementer-ref) |
| Android Key Attestation | certificate chain up to the Google root. It shows chip type, single-use limit, bootloader and app. | makes the single-use limit **verifiable offline** for the recipient. Mandatory for devices with Google services (CDD 9.11/H-0-5). | [Key Attestation](https://developer.android.com/privacy-and-security/security-key-attestation), [Android 16 CDD](https://source.android.com/docs/compatibility/16/android-16-cdd) |
| Android Protected Confirmation | have text confirmed on the isolated chip screen | no. Only protects against substituted amounts, not against double spending. Very few devices; deprecation had already been decided and was then reverted. | [deprecate commit](https://gerrit.omnirom.org/plugins/gitiles/android_frameworks_base/+/9d8db140d472526a6a2b2bebd510441592f824c8%5E1..9d8db140d472526a6a2b2bebd510441592f824c8), [revert](https://gitlab.e.foundation/e/os/android_frameworks_base/-/commit/804101b8047e255a102659ef8006f3f296efa7fe), [docs](https://developer.android.com/training/articles/security-android-protected-confirmation) |
| Weaver (Android) | nothing: only for the system's lock-screen secrets | no | AOSP HAL, not for apps |
| StrongBox (separate security chip) | the same Keystore functions, slower (RSA key 9.2 s on Pixel 8) | same as single-use keys; only the manufacturer loads its own applets | [KeyDroid, arXiv 2507.07927](https://arxiv.org/html/2507.07927v1); StrongBox is only "recommended" in the CDD |
| Play Integrity | verdict from Google's server | no, **online** only | n/a |
| iOS Secure Enclave | sign with a P-256 key, no usage limit | no | feasibility report 1.2 |
| iOS App Attest | counter per key | no. Double spending is only **detected** if a server sees all counter values. | [Apple App Attest](https://developer.apple.com/documentation/devicecheck/establishing-your-app-s-integrity) |
| Windows TPM 2.0 | keys, NV counters (64 bit, increment only) | **theoretically yes**, design in section 3. But it needs owner rights to create them and is **not verified**. | [TPM NV Indexes](https://link.springer.com/chapter/10.1007/978-1-4302-6584-9_11), [tpm2_policynvwritten](https://tpm2-tools.readthedocs.io/en/stable/man/tpm2_policynvwritten.1/), [TBS error OWNERAUTH_NOT_FOUND](https://learn.microsoft.com/en-us/windows/win32/tbs/tbs-return-codes) |
| Feature phone / KaiOS | no keystore for third-party apps | no | n/a |

## 2. How BYTE can use the single-use key without a balance in the chip and without limits

Today's vault wants to debit, increment the counter and sign in a single step inside the chip (ARCHITECTURE 4). No app can do that on any phone. But it also works without a balance in the chip: count in **coins instead of an account**.

1. **Coin = amount + single-use key.** Every payment received belongs to a fresh single-use key of the recipient with `maxUsageCount = 1`. It lives in the chip, and its attestation shows `USAGE_COUNT_LIMIT=1` as hardwareEnforced.
2. **Paying = spending the coin once.** The coin key signs exactly one receipt: x to the recipient key, the remainder to a new single-use key of the payer. The amount is free, so there is **no amount limit**. The sum of the outputs must equal the input, and the recipient checks that.
3. **A second time does not work.** The chip refuses the second signature. Double spending then means: breaking the chip. Tampering with the app is not enough.
4. **The recipient checks offline:**
 - the signature;
 - the attestation chain of the coin key up to the Google root;
 - `USAGE_COUNT_LIMIT=1` hardwareEnforced, a locked bootloader and the BYTE app ID;
 - the provenance of the coin, all the way back to genesis.

What this costs and where it snags:

- **Provenance grows with every hand-over.** Without consolidation by an online service, every coin gets larger with each hand-over. This is a known theoretical limit (Chaum & Pedersen 1992, in the feasibility report).
- **Few live coins.** RPMB holds only a limited number of live single-use keys. The app therefore has to merge coins more often.
- **Paying needs back and forth.** The payer first has to obtain the recipient key together with its attestation. The cash route (receipt on a USB stick, no contact) only works if the recipient key is already known.
- **Code change required.** The vault has to be switched from the account model to coins. The `Vault` interface stays, but `Receipt` gets inputs and outputs.

## 3. Windows TPM: one possible design, not verified

A TPM NV field can be created so that it can be written exactly once and never deleted. Writing is only possible through a policy with `PolicyNvWritten(NO)`, deleting through `POLICY_DELETE` with a policy that can never be satisfied.

- **Coin:** one field per coin. Spending means writing the receipt hash into it.
- **Proof:** `NV_Certify` with an attested key proves the content.
- **Protection:** a second write fails inside the TPM.

Catches:

- **Owner rights:** creating fields needs the owner authorization. Windows manages it itself, and whether an ordinary app can obtain it is **not verified** (probably not). A forum case failed with `TPM_RC_BAD_AUTH` (a public tpm2 mailing-list thread of June 2020).
- **Little memory:** the TPM has only a few kB of NV storage, so only a few coins.
- **Attackable fTPMs:** firmware TPMs can be cracked (faulTPM, feasibility report).
- **Different roots:** the manufacturer roots (EK certificates) differ from Android.

## 4. Measurement on the project's own device

Query `adb shell pm list features` on 2026-12-10 :

```
phone C, Android 14, first_api_level 31 (= launched with Android 12)
feature:android.hardware.hardware_keystore=41
feature:android.hardware.se.omapi.uicc
```

- `hardware_keystore=41` means Keymaster 4.1 (KeyMint would report 100 and higher).
- `keystore.single_use_key`, `keystore.limited_use_key` and StrongBox are missing.
- **Result:** a mid-range phone from 2022 with a current Android cannot enforce the single-use key in hardware. It is not suitable as a value vault, only for trust mode.
- The other phones (phone D, phone A) were "unauthorized" or "offline" over adb. **Not checked.**

**Follow-up measurement with the measuring app (2026-12-10, `android/messapp`, raw data `docs/measurements/phone C-g60-2026-12-10.json`):** the single-use key was created in the TEE, attestation version 3 (Keymaster 4.1, security level TEE, bootloader locked, boot state "Verified", chain of 4 certificates, chain signatures valid). The second signature fails (`KeyPermanentlyInvalidatedException`), but `USAGE_COUNT_LIMIT` appears in no list of the attestation: Android software enforces the limit, the chip does not prove it. **Traffic light yellow: online mode only.**

**In-house phone D (phone D, phone D), 2026-12-10 05:5x over SSH through WireGuard:** Android 10 (SDK 29). `setMaxUsageCount` only exists from Android 12 (SDK 31): **red, online mode only**. The measuring app did not run there (no adb; installing would need a tap on the phone). phone E and phone A: adb "unauthorized", not measured.

## 5. Prevalence in poorer countries

| Figure | Value | Source |
|---|---|---|
| Android versions in Africa (StatCounter, June 2026) | 16: 16.6%, 15: 14.7%, 14: 14.1%, 13: 15.2%, 12: 11.9%, 11: 10.2%. Android 12 and newer together **about 72%**. | [StatCounter Africa](https://gs.statcounter.com/android-version-market-share/all/africa) |
| Manufacturers in Africa | Market leader about 32-37% | [StatCounter](https://gs.statcounter.com/vendor-market-share/mobile/africa) |
| Manufacturers in Nigeria (Sept. 2026) | Tecno 20.5%, Infinix 16.9%, Itel 4.8%, together about 42% Transsion budget devices (MediaTek/Unisoc) | [StatCounter Nigeria](https://gs.statcounter.com/vendor-market-share/mobile-tablet-console/nigeria) |
| Smartphone share in Sub-Saharan Africa | figure uncertain, about 50-60% of connections. The biggest hurdle is price; a 40 USD phone would bring 20 million people onto the mobile internet. | [GSMA Oct. 2025](https://www.gsma.com/newsroom/press-release/gsma-and-leading-african-operators-propose-minimum-requirements-for-affordable-4g-smartphones/), [GSMA Mobile Economy Africa 2026](https://www.gsma.com/solutions-and-impact/connectivity-for-good/mobile-economy/wp-content/uploads/2026/06/The-Mobile-Economy-Africa-2026.pdf) |
| Feature phones in India | 200-400 million users depending on the source; over 175 million JioPhone/JioBharat (KaiOS) sold | [TechCrunch](https://techcrunch.com/?p=2806846), [GSMA Jio](https://www.gsma.com/solutions-and-impact/connectivity-for-good/mobile-for-development/country/india/how-jio-is-improving-handset-affordability-and-access-for-the-underserved-in-india/) |
| Smartphones with a TEE keystore | almost all with Google services (mandatory per CDD 9.11, attestation since Android 8) | [Android 16 CDD](https://source.android.com/docs/compatibility/16/android-16-cdd) |
| Smartphones with a single-use key **in hardware** | **no published figure found.** No CDD requirement found. The phone C does not have it. | own measurement |

**Estimate (not measured):**

- Single-use keys in hardware are probably found mainly on newer Pixel and large-vendor devices from the mid-range up.
- In Africa, South Asia and Latin America this is likely **well under a quarter** of the phones in use.
- Counting feature phones, it is even less.

## 6. Ruled out (addendum)

- **SIM/eSIM applet:** only whoever holds the card's keys (the carrier, OTA via SCP80/SCP03) can load applets. Whether an app may reach the applet through OMAPI is governed by access rules on the SIM (ARA-M), which the carrier also sets. The phone C reports OMAPI (`se.omapi.uicc`), but without a carrier that is useless. Examples such as the e-CNY SIM wallet run with carriers ([Ledger Insights](https://www.ledgerinsights.com/digital-rmb-yuan-cbdc-sim-card-wallet-offline-payments/)). Not pursued further, per the addendum.
- **Also ruled out:** overlay/sticker SIMs, own eSIM as an MVNO, NFC cards, Apple NFC & SE Platform (contract).

## 7. Conclusion

1. **Only these are truly secure offline:** Android phones that report the single-use key in hardware, with coins instead of accounts (section 2). That needs no partner, no hardware and no limits in the protocol.
2. **A gap remains even there:**
 - leaked attestation keys (keyboxes);
 - TEE and boot ROM vulnerabilities (a large vendor, MediaTek; feasibility report 3);
 - Google can change its root (new root from 2026-02-01), and genesis has to follow.

 Offline, the recipient sees no revocation list. Without limits, the damage per vulnerability is therefore bounded only by the double-spend proof, that is, only at the next encounter. This does not make double spending "impossible", only expensive.
3. **For all other devices** (most in poorer countries, all iPhones, PCs and feature phones) only what the core already has remains: trust mode with a warning, or valid only after an online check.
4. **Cost:** no money, no partner. BYTE becomes dependent on Google's attestation, without a contract. Legally nothing changes compared with the core (financial regulation later, not legal advice).

**Recommendation and next step:** rebuild the prototype's `Vault` to use coins with single-use keys, first as a software simulation with tests. Add a small Android measuring app that checks on any phone: single-use key in hardware? Does the attestation show `USAGE_COUNT_LIMIT`? Does the second signature fail? That produces real figures instead of estimates.
