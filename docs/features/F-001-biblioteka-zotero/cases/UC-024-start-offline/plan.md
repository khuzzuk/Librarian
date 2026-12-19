# UC-024 — Plan pierwszego uruchomienia

[Specyfikacja](spec.md) · [Windows 11](../../../../adr/0010-windows.md)

- [ ] Udostępnić rozpoczęcie pracy lokalnej i późniejszą konfigurację.
- [ ] KA-01 — W czystym profilu na Windows 11 odłączyć sieć i przejść do pustej biblioteki bez podawania danych konta ani ścieżki.
- [ ] KA-02 — Uruchomić program ponownie, wskazać katalog testowy i po przywróceniu połączenia skonfigurować konto testowe w tej samej bibliotece.

- [ ] KA-03 — Utworzyć opis offline i przygotować odrębny opis na koncie testowym. Połączyć konto i sprawdzić obie pozycje po obu stronach bez dodatkowego polecenia.
- [ ] KA-04 — Przed połączeniem nadać różnym publikacjom lokalnie i na koncie numer 0042. Dodać po obu stronach również pozycje bez konfliktów. Sprawdzić zachowanie obu opisów, brak eksportu konfliktowej pozycji, zgłoszenie oraz ukończenie pozostałych transferów.

## Weryfikacja implementacji

Test `zotero::tests::offline_number_collision_preserves_both_and_initial_count` wykrywa kolizję przy pierwszym połączeniu i zachowuje oba opisy. Uruchomienie z katalogu projektu Cargo: `cargo test zotero::tests::offline_number_collision_preserves_both_and_initial_count`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.

Sprawdzić brak nowego zadania po edycji oraz próbie ręcznego odświeżenia.
Odbiór pauzy — paused_sync_starts_no_worker sprawdził oba tryby wyzwalania. 103 testy offline przeszły.
