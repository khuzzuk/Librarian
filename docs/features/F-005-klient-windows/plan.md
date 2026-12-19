# Plan — F-005 Klient Windows (tylko odczyt)

[Specyfikacja](spec.md) · [ADR-0064](../../adr/0064-tryb-klienta-i-pelny-stan-json.md) · [ADR-0053](../../adr/0053-natywny-google-drive.md) · [ADR-0058](../../adr/0058-lokalna-lektura-android.md)

- [x] Zrealizowano i zweryfikowano [UC-001 Tryb Klienta i pobieranie bibliografii](cases/UC-001-tryb-klienta-i-pobieranie/plan.md) (KA-01, KA-02, KA-03).
- [x] Zrealizowano i zweryfikowano [UC-002 Pobieranie na żądanie i otwieranie materiałów](cases/UC-002-pobieranie-i-otwieranie-materialow/plan.md) (KA-02, KA-04).
- [x] Zweryfikowano reguły wspólne (`cargo fmt --check` poprawne, `cargo test` 179 zaliczonych, 0 błędów, 9 pominiętych, 0 ostrzeżeń kompilacji; brak wywołań zapisu do Drive w `client.rs`) oraz wdrożono wydanie `release` do `A:/2/Librarian/Librarian.exe` z zachowaniem `Data` i `Runtime`. SHA-256 wydania i wdrożonego EXE zgodne: `E1448075BC5B8FADE062B5BAF91BEFAD019EFC9E98C5C830A98FB9B385558D26` (2026-12-19). Odbiór logowania OAuth i pobierania na rzeczywistym koncie Google pozostaje do ręcznego sprawdzenia na drugim komputerze.
