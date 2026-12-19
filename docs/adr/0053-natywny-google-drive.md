# ADR-0053 — Natywny klient Google Drive

Status — przyjęty, 2026-12-08.

Właściciel wybrał zastąpienie zewnętrznego klienta bezpośrednią integracją. Spośród pozostawienia rclone i implementacji Drive API wybieramy OAuth 2.0 dla aplikacji desktopowej, PKCE i lokalny callback. Librarian używa reqwest, sum SHA-256 i sesji wysyłania Google. Prywatne dane połączenia chroni Windows DPAPI. Zakres drive.file pozwala aktualizować pliki dostępne dla tego klienta OAuth; po zmianie projektu wcześniejsza kopia może być niewidoczna. Rejestrację aplikacji Google dostarcza wydawca lub użytkownik.

Zastępuje [ADR-0051](0051-kopia-drive.md) i [ADR-0052](0052-klient-oauth-drive.md). [Plan funkcji](../features/F-003-kopia-katalogu/plan.md)
