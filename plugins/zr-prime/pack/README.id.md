<p align="center">
  <img src="assets/logo.svg" width="96" height="96" alt="Logo ZR Prime">
</p>

<h1 align="center">ZR Prime</h1>

<p align="center">
  <a href="README.md">English</a> | <strong>Bahasa Indonesia</strong>
</p>

<p align="center">
  Empat aturan kerja yang selalu aktif dan 13 skill <code>zr-*</code> untuk <strong>Antigravity Desktop</strong> (macOS, Linux, Windows) serta <strong>Antigravity ZR (Android)</strong>.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/skills-13%20zr--*-6D28D9" alt="13 skill zr-*">
  <img src="https://img.shields.io/badge/Desktop%20%2B%20Android-compatible-0E7490" alt="Kompatibel Desktop dan Android">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-FBBF24" alt="Lisensi Apache 2.0"></a>
</p>

---

ZR Prime hanya berisi file Markdown, metadata JSON, dan logo SVG. Tidak ada binary yang perlu dikompilasi, tidak ada shell hook, dan tidak ada skrip setup tambahan, jadi satu folder yang sama bisa langsung dipakai di Desktop maupun Android.

Saya membuat plugin ini supaya agent tidak asal menambal gejala bug atau mengklaim tes lulus tanpa benar-benar menjalankannya. Tiap skill berisi langkah praktis yang terpakai langsung saat ngoding, merapikan UI, review, sampai rilis.

## Instalasi

### Antigravity Desktop (macOS, Linux, Windows)

Pasang dari GitHub lewat CLI:

```bash
agy plugin install https://github.com/zamallrock/zr-prime
```

Kalau lebih suka salin manual, pastikan `plugin.json` ada langsung di dalam folder `zr-prime/` (bukan bersarang di `zr-prime/zr-prime/`), lalu restart Antigravity Desktop:

| Platform | Lokasi folder |
| :--- | :--- |
| macOS / Linux | `~/.gemini/config/plugins/zr-prime/` |
| Windows | `%USERPROFILE%\.gemini\config\plugins\zr-prime\` |

Di macOS dan Linux, atur izin direktori ke `0700` dan izin file ke `0600`.

### Antigravity ZR (Android)

Buka **Plugins > Marketplace > Built for Antigravity ZR**, lalu ketuk **Add** pada **ZR Prime**. Plugin langsung aktif tanpa unduhan atau perintah tambahan.

Kalau ingin menyalin manual di Android, taruh folder di `$HOME/.gemini/config/plugins/zr-prime/` dengan mode `0700` untuk direktori dan `0600` untuk file.

## Aturan selalu aktif (`rules/AGENTS.md`)

Keempat aturan ini aktif selama ZR Prime dinyalakan:

1. **Scope lock dan rencana proporsional:** jangan ubah atau refactor kode yang sudah berjalan normal di luar permintaan; baca file terdampak dan tulis rencana singkat berurutan sebelum mengubah logika inti atau banyak file, tanpa rencana berlebihan untuk edit ringan 1 sampai 3 file.
2. Reproduksi bug atau tes yang gagal dan lacak akar masalahnya dulu sebelum menulis patch. Berhenti dan tinjau ulang asumsi kalau dua percobaan perbaikan gagal.
3. Jalankan ulang perintah verifikasi setelah edit terakhir, lalu laporkan output asli dan exit code-nya sesuai tingkat risiko (cek terarah untuk edit kecil; build, tes, dan E2E penuh sebelum rilis atau perubahan inti).
4. Jaga UI agar terbaca dan aksesibel (kontras WCAG AA, area sentuh `>= 44x44px`, tanpa overflow horizontal di mobile maupun desktop, fokus keyboard berfungsi). Pakai alur penuh `zr-ui-polish`, `zr-svg-polish`, dan `zr-copywriting` untuk perubahan besar, dan cek cepat (kontras, XML, atau 5 poin prosa) untuk revisi ringan.

Kalibrasi severity dan cakupan tetap terukur: `[blocking]` dan `Request Changes` hanya untuk bug fungsional/regresi yang dapat direproduksi, celah keamanan yang bisa dieksploitasi atau kebocoran secret di file tracked, serta kegagalan build/tes/integritas rilis. Hardening teoritis, edge case langka, dan catatan gaya cukup berlabel `[advisory]` atau `[nit]` tanpa over-hardening atau permintaan refactor pada kode stabil di luar cakupan.

## Urutan alur kerja dan 13 skill

Antigravity menampilkan folder skill secara alfabetis. Untuk pemakaian sehari-hari, urutannya mengikuti tujuh tahap ini:

1. **Rencana dan kode:** `rules/AGENTS.md`, `zr-rust`, `zr-typescript`
2. **UI dan aset visual:** `zr-ui-polish`, `zr-svg-polish`
3. **Debug:** `zr-debugging`
4. **Tes:** `zr-tdd`, `zr-e2e-testing`
5. **Review dan keamanan:** `zr-code-review`, `zr-security-audit`, `zr-secrets-guard`, `zr-mobile-security`
6. **Git dan PR:** `zr-git-workflow`
7. **Dokumentasi dan publikasi:** `zr-copywriting`

| Tahap | Skill | Cakupan |
| :---: | :--- | :--- |
| 1 | `zr-rust` | Error bertipe (`thiserror` atau `Display + Error` std), ownership dan invarian `unsafe`, jebakan async Tokio, build Desktop dan Android ARM64, serta cek Cargo |
| 1 | `zr-typescript` | Flag `tsconfig` ketat, narrowing `unknown` tanpa `any` atau `as` cast sembarangan, discriminated union dengan `assertNever`, error async aman, dan kompatibilitas ESM/CJS |
| 2 | `zr-ui-polish` | Triage UI tiga tingkat, ritme spasi `4px`, surface netral, checker kontras WCAG AA (Python stdlib), target sentuh mobile `>= 44x44px`, CSS logis lokalisasi/RTL, dan verifikasi Chromium desktop/mobile |
| 2 | `zr-svg-polish` | Ikon UI `24x24` dan logo `512x512` orisinal, keseimbangan optis, tema `currentColor`, ID `<defs>` unik, validator XML/keamanan Python stdlib, dan lembar preview light/dark berbagai ukuran |
| 3 | `zr-debugging` | Debugging akar masalah empat tahap di Rust, Node/TypeScript, Python, dan shell (Desktop serta Android Bionic) lengkap dengan format laporan lima bagian |
| 4 | `zr-tdd` | Siklus RED-GREEN-REFACTOR, pencegahan jalan pintas, dan verifikasi ulang output perintah terbaru sebelum menyatakan lulus |
| 4 | `zr-e2e-testing` | Alur pengguna utama, urutan locator (`getByRole`, `getByLabel`, `getByTestId`), wait deterministik tanpa sleep statis, cek overflow mobile/desktop, dan eksekusi headless |
| 5 | `zr-code-review` | Review PR dan git diff empat tahap dengan label `[blocking]`, `[advisory]`, `[nit]`, dan `[question]` (`[blocking]` khusus bug terverifikasi, celah keamanan/secret tracked, dan kegagalan build/tes/integritas rilis) beserta verdict jelas |
| 5 | `zr-security-audit` | Pemetaan trust boundary, threat model STRIDE, cek OWASP (IDOR, injection, path traversal dengan `realpath`, SSRF, kripto), dan pengamanan CI/CD |
| 5 | `zr-secrets-guard` | Pemindaian secret tanpa Docker (termasuk mode `--staged` lewat `git show`), izin `0700`/`0600` dan ACL Windows, backend secret CI, serta rotasi saat bocor |
| 5 | `zr-mobile-security` | Hardening OWASP MASVS untuk Android Manifest/IPC, WebView, Keystore/Keychain, App Links, OAuth PKCE, dan cek APK |
| 6 | `zr-git-workflow` | `git bisect run` otomatis, `git worktree`, pemulihan `git reflog`, rebase interaktif lokal dengan autosquash, cherry-pick, dan setelan Git Android Bionic |
| 7 | `zr-copywriting` | 53 pengecekan pola prosa, kalibrasi gaya, alur Draft-Audit-Final, 11 aturan inline, dan 18 item checklist tulisan natural |

## Lisensi

Hak cipta 2026 zamallrock. Berlisensi [Apache License 2.0](./LICENSE).
