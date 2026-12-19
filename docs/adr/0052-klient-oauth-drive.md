# ADR-0052 — Własny klient OAuth dla Google Drive

Status — zastąpiony przez [ADR-0053](0053-natywny-google-drive.md).

Wspólny klient z [ADR-0051](0051-kopia-drive.md) osiągnął limit rejestracji użytkowników. Rozważono czekanie na dostępność wspólnego klienta i import poświadczeń aplikacji desktopowej. Przyjmujemy import pliku JSON, aby umożliwić autoryzację z limitem projektu właściciela. Librarian zapisuje profil roboczy w lokalnym katalogu użytkownika Windows i zastępuje docelowy profil po sukcesie OAuth. Token i sekret klienta podlegają ochronie dostępu do tego katalogu. Kopia i odnowienie połączenia używają tego samego profilu. [Plan UC-001](../features/F-003-kopia-katalogu/cases/UC-001-aktualizacja-drive/plan.md)
