# ADR-0055 — Pełne opisy w mobilnym indeksie

Status — przyjęty, 2026-12-08.

Właściciel poprosił o wysyłanie pełnych danych bibliograficznych z Windows na Google Drive. Osobny plik wymagałby koordynacji dwóch wersji bibliografii. Rozszerzamy więc indeks z [ADR-0054](0054-biblioteka-android.md) o pola opcjonalne dla dotychczasowego czytnika.

Pole `zotero` przechowuje pełny obiekt lokalnego rekordu z zachowaniem typów JSON i pól rozszerzeń. Hierarchia i członkostwo kolekcji oraz relacje z książkami pochodzą z tej samej transakcji odczytu SQLite. Przesłanie samego JSON może opublikować ścieżkę do nowego PDF przed skopiowaniem materiału. Zwykła synchronizacja wysyła materiały w pierwszej kolejności.

[Plan publikacji](../features/F-003-kopia-katalogu/cases/UC-002-publikacja-bibliografii/plan.md)
