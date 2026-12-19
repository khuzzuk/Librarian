# Specyfikacja F-003

KA-05. Bibliografia i kopia Katalogu korzystają z tych samych trwałych sum SHA-256.

KA-04. Po aktualizacji materiałów ten sam przebieg publikuje indeks aktywnych opisów zgodny z [UC-002](cases/UC-002-publikacja-bibliografii/spec.md).

KA-01. Kopia zachowuje względne ścieżki zwykłych plików każdego typu w Katalogu. Dowiązania pozostają poza zakresem.

KA-02. Zmiany płyną z Katalogu do Drive. Po usunięciu lub zmianie nazwy lokalnego pliku jego poprzednia ścieżka pozostaje w chmurze.

KA-03. Program sam obsługuje logowanie OAuth i przesyłanie do Google Drive API v3.

KA-06. Eksport `bibliografia.json` zachowuje wersję 1 zgodną z Androidem i rozszerza dokument o pełny stan lokalnej biblioteki zgodnie z [UC-002](cases/UC-002-publikacja-bibliografii/spec.md) i [ADR-0064](../../adr/0064-tryb-klienta-i-pelny-stan-json.md).
