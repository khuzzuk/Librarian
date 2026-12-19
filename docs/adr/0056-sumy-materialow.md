# ADR-0056 — Trwałe sumy materiałów

Status — przyjęty na podstawie wymagania właściciela, 2026-12-08.

Synchronizacja i eksport potrzebują tego samego SHA-256 również po restarcie. Jeden plik może należeć do kilku opisów. Zapisujemy sumy według ścieżki i metadanych wersji pliku w osobnej bazie SQLite obok biblioteki. Dzięki temu zapis sum nie blokuje transakcji odczytu bibliografii. Powielanie wpisów w rekordach Zotero wymagałoby modyfikacji danych źródłowych.

W JSON każdy opis otrzymuje własne odwołania do plików z sumami. Zmiana tożsamości, rozmiaru lub dostępnych czasów wersji pliku powoduje odczyt treści. Trafność ponownego użycia zależy od metadanych udostępnionych przez system plików.

[Aktualizacja](../features/F-003-kopia-katalogu/cases/UC-001-aktualizacja-drive/plan.md) · [Eksport](../features/F-003-kopia-katalogu/cases/UC-002-publikacja-bibliografii/plan.md)
