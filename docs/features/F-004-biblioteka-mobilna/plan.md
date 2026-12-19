# Plan F-004

- [x] Wydanie Android 1.4 wdrożono do A:/2/Librarian/Librarian-Android.apk. SHA-256 kopii zgodna z pakietem Gradle: E489C3057ACDA8CBD8284AA3A9A6AF4C29697E9450A0F2AB931EEC5B9E6431C4. Test mobilny przeszedł, formatowanie Rust poprawne, 174 testy zaliczone i 10 pominiętych.

- [x] APK 1.3 wdrożono do A:/2/Librarian/Librarian-Android.apk. SHA-256 zgodna z pakietem Gradle: 2C7FFC8CF5B3791ED89FD86FFEA520B5DC55DE27AF14A283E674C23120E8CC12. Testy mobilne [UC-001](cases/UC-001-czytanie-na-androidzie/plan.md) i [UC-002](cases/UC-002-odnajdywanie-publikacji/plan.md) przeszły. Formatowanie Rust poprawne, 174 testy zaliczone, 10 pominiętych.

- [x] Sprawdzono [UC-002 — odnajdywanie publikacji](cases/UC-002-odnajdywanie-publikacji/plan.md). APK 1.2 wdrożono do A:/2/Librarian/Librarian-Android.apk. SHA-256 zgodna z pakietem Gradle: 9F7AF7975A2631BF1C461746ADF9F0341F4630C2E5E6DED2A94555B8DE1A938C.

- [ ] Odebrać KA-01 i KA-02 przez [UC-001](cases/UC-001-czytanie-na-androidzie/plan.md) zgodnie z [ADR-0054](../../adr/0054-biblioteka-android.md).

APK 1.1 skopiowano do `A:/2/Librarian/Librarian-Android.apk` i potwierdzono zgodność SHA-256 z pakietem zbudowanym przez Gradle: `68893CB93328B7B94357EB265D732F7C84021F7FCC1B035819F0CBB813BB726D`. Test emulatora potwierdził ikonę, pierwszy start, obsługę błędu Google i renderowanie PDF z podstawionymi odpowiedziami Drive. Formatowanie Rust poprawne, 174 testy zaliczone, 10 pominiętych.

Android 1.5. ReaderCheck przeszedł na emulatorze Android 17. Wdrożono APK z sumą SHA-256 `CE36CCC81C1968536195FBEA01D8FDDE77ACB61AB3E6839D84F56B5DC5BF01EC`.
