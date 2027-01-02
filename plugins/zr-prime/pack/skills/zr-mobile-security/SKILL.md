---
name: zr-mobile-security
description: Hands-on OWASP MASVS mobile security implementation and hardening for Android (Manifest, IPC, WebView, Keystore, network config, APK checks), iOS (Keychain, ATS, Universal Links), and cross-platform apps (React Native, Flutter). Use when implementing or reviewing mobile storage, WebViews, deep links, mobile OAuth/PKCE, or Android/iOS manifests.
---

# ZR Mobile Security

Implement and review platform-specific mobile security controls following OWASP MASVS across Android, iOS, and cross-platform apps.

## Use this skill when

- Hardening `AndroidManifest.xml`, `network_security_config.xml`, exported components, or Android APK builds
- Configuring or reviewing `WebView` / `WKWebView` settings, JavaScript bridges, or URL allowlists
- Implementing mobile credential storage (Android Keystore, `EncryptedSharedPreferences`, iOS Keychain), biometrics, or OAuth 2.0 + PKCE
- Securing deep links, App Links, Universal Links, or Intent/URI handling
- Reviewing Android/iOS/React Native/Flutter code for mobile-specific vulnerabilities

## Do not use this skill when

- Running a general backend/cloud/CI-CD OWASP threat model (use `zr-security-audit`)
- Scanning Git repositories for committed API keys or managing Vault/CI secrets (use `zr-secrets-guard`)
- Performing non-security code review of UI or business logic (use `zr-code-review`)

## 1. Android Manifest and IPC Hardening

Check every release `AndroidManifest.xml` for these attributes:

- `android:debuggable="false"` (never ship debuggable release builds).
- `android:allowBackup="false"` (or supply restrictive `android:dataExtractionRules` / `fullBackupContent` excluding tokens, keys, and session DBs).
- `android:usesCleartextTraffic="false"` and configure `android:networkSecurityConfig="@xml/network_security_config"` forbidding cleartext traffic and trusting system CAs only in release builds (`<certificates src="system" />`, never `user` in release).
- Set `android:exported="false"` explicitly on every `activity`, `service`, `receiver`, and `provider` that does not need external launch.
- Protect any intentionally exported component with a signature-level custom permission or strict caller signature/input validation.
- Validate all incoming `Intent` actions, extras, MIME types, and URI parameters before acting on them (prevent intent redirection and path traversal via `ContentResolver`).

## 2. WebView Security (Android & iOS)

Apply least-privilege settings whenever embedding web content:

```kotlin
webView.settings.apply {
    javaScriptEnabled = false // Enable only when strictly required for trusted origins
    allowFileAccess = false
    allowContentAccess = false
    @Suppress("DEPRECATION")
    allowFileAccessFromFileURLs = false
    @Suppress("DEPRECATION")
    allowUniversalAccessFromFileURLs = false
    safeBrowsingEnabled = true
    mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
}
```

- For **app-owned fixed-origin WebViews**, override `shouldOverrideUrlLoading` (and `WKNavigationDelegate` on iOS) with an explicit `https` scheme check and exact host allowlist (`uri.host in allowedHosts`, never `url.contains("example.com")`).
- For **general auth/SSO or multi-region login WebViews** (where providers redirect across regional domains such as `accounts.google.co.id`, IdP/2FA/CAPTCHA hosts, or `about:blank`/`about:srcdoc` sub-frames), avoid brittle `.com`-only allowlists that silently break sign-in. Enforce `https` on main-frame navigations, reject `userInfo@`, loopback/private/IP literals, and local hostnames, parse hosts safely without rejecting valid query characters, and log redacted rejections.
- Never expose `@JavascriptInterface` (Android) or `WKScriptMessageHandler` (iOS) to arbitrary third-party or HTTP pages; validate message schemas and origin inside every bridge method.
- Never run third-party OAuth sign-in inside an embedded WebView; use Custom Tabs (`androidx.browser`) / `ASWebAuthenticationSession` with PKCE.
- Clear cookies, cache, and form data on logout.

## 3. Secure Mobile Storage and Sandbox Hygiene

- **Android:** store secrets and encryption keys in Android Keystore (hardware-backed when available) or `EncryptedSharedPreferences`; store local app credentials in app-private internal storage (`context.filesDir`, directory mode `0700`, file mode `0600`).
- **iOS:** store tokens/keys in Keychain Services with `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly` (or `WhenUnlockedThisDeviceOnly` for sensitive interactive data), never `UserDefaults` or plaintext `.plist`.
- **Never write tokens, cookies, API keys, or private keys to shared/external storage** (`/sdcard/`, `/storage/emulated/0/`, world-readable media directories).
- **Logging and screen capture:** strip tokens, passwords, and PII from `Log.*`, `print`, and crash reporters; apply `WindowManager.LayoutParams.FLAG_SECURE` on screens displaying credentials or recovery phrases.
- **Cross-platform (React Native / Flutter):** validate every payload crossing native bridges / platform channels; use `react-native-keychain` or `flutter_secure_storage` instead of `AsyncStorage` / `SharedPreferences`.

## 4. Deep Links, Authentication, and Network Security

- Prefer verified Android App Links (`android:autoVerify="true"`) and iOS Universal Links over custom URL schemes that any app can claim.
- Use OAuth 2.0 Authorization Code flow with PKCE (`S256`) and validate the `state` parameter on callback.
- Require strong biometric verification backed by a `CryptoObject` (Android) / `LAContext` access control (iOS), not a simple boolean callback that instrumentation can bypass.
- Enforce TLS 1.2+ with standard hostname verification; never install a trust-all `X509TrustManager` or always-true `HostnameVerifier`. Add certificate pinning with a backup pin and rotation plan for high-risk endpoints.

## 5. Verification Commands

Run these checks against source and built Android artifacts when tools are present:

```bash
# High-signal Android/WebView defects (grep exit 1 = clean; verify any hit directly)
grep -rnE 'debuggable="true"|allowBackup="true"|usesCleartextTraffic="true"|allowFileAccessFromFileURLs\s*=\s*true|allowUniversalAccessFromFileURLs\s*=\s*true|MIXED_CONTENT_ALWAYS_ALLOW|TrustManager|HostnameVerifier' .

# Context-dependent flags (legitimate in WebView apps or launcher/intent components; review origin/caller guards instead of flagging blindly)
grep -rnE 'exported="true"|javaScriptEnabled\s*=\s*true|JavascriptInterface|allowFileAccess\s*=\s*true|allowContentAccess\s*=\s*true' .

# Verify APK signature and certificate chain (Android build output)
apksigner verify --verbose --print-certs app-release.apk

# Inspect compiled manifest attributes (when aapt2 is installed)
aapt2 dump xmltree app-release.apk AndroidManifest.xml | head -n 120

# Verify internal credential file permissions (0700 dirs, 0600 files)
stat -c '%a %n' <secret-dir> <secret-file>
```

## Safety

- Do not disable TLS verification, weaken sandbox permissions, or ship `debuggable="true"` even temporarily in release branches.
- Avoid over-hardening working mobile flows: treat theoretical hardening ideas without a concrete exploit path as non-blocking `[advisory]` notes rather than breaking verified user journeys.
- Test deep links, WebViews, and APK signing using isolated debug/staging accounts and test keystores kept outside Git.
