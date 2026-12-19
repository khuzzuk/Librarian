# UC-003 — Otwarcie katalogu lub innego pliku

[Specyfikacja](spec.md) · [ADR-0007](../../../../adr/0007-numer-katalogowy.md)

- [x] Zastosować reguły dopasowania i udostępnić ich otwieranie przez system.
- [ ] KA-01 — Dla publikacji bez PDF-u otworzyć katalog i sprawdzić jego ścieżkę w menedżerze plików.
- [ ] KA-02 — Dla drugiej publikacji otworzyć lokalny plik tekstowy i sprawdzić wybrany plik w domyślnej aplikacji.

## Wynik sprawdzenia

KA-01 i KA-02 — `MaterialView::open` przekazuje katalog lub dokument do Windows, a przy braku skojarzenia uruchamia systemowy wybór aplikacji. Próby z Eksploratorem i edytorem tekstu pozostają do wspólnego odbioru.
