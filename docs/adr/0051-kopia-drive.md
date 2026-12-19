# ADR-0051 — Kopia Katalogu na Google Drive

Status — zastąpiony przez [ADR-0053](0053-natywny-google-drive.md).

Potrzebujemy jednostronnej aktualizacji wskazanej przez właściciela projektu. Własny klient API wymaga obsługi OAuth, wznawiania transferów i porównania zawartości. Wybrano klienta rclone z połączeniem typu `drive` i operacją `copy --checksum`, która obsługuje te zadania i zachowuje pliki obecne wyłącznie w chmurze. Konto autoryzuje użytkownik w rclone. Librarian zapisuje w ustawieniach ścieżkę Katalogu objętego automatyczną kopią. Wdrożenie wymaga dostępności rclone. [Plan F-003](../features/F-003-kopia-katalogu/plan.md)
