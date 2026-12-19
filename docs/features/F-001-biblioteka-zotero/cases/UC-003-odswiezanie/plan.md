# UC-003 — Plan odświeżania

[Specyfikacja](spec.md) · [Źródło danych](../../../../adr/0002-konto-zotero.md)

- [ ] Doprecyzować zakres zmian oraz obsługę przerwanego pobrania.
- [ ] Udostępnić polecenie „Odśwież” i obsłużyć pobieranie nowych opisów.
- [ ] KA-01 — Po imporcie dodać publikację w Zotero. Porównać listę przed kliknięciem i po kliknięciu „Odśwież”, a następnie sprawdzić pola i tagi nowej pozycji.
- [ ] KA-02 — Kliknąć „Odśwież” ponownie i porównać liczbę pozycji.

Wyniki prób zapisano poniżej.

- [ ] KA-03 — Przygotować dwa opisy, jeden z nowszą zmianą na koncie, drugi z nowszą zmianą lokalną. Odświeżyć bibliotekę i sprawdzić, że oba zachowują nowsze dane.

[Decyzja o synchronizacji](../../../../adr/0003-synchronizacja.md)

- [ ] KA-03 — Zmienić lokalnie tytuł, a na koncie tag tej samej publikacji. Sprawdzić wynik operacji dla obu kolejności edycji, porównując wszystkie pola i tagi z późniejszą wersją. [ADR-0004](../../../../adr/0004-nowsza-wersja-opisu.md)

## Weryfikacja implementacji

Test `sync::tests::lost_reply_survives_restart_then_downloads_remote_edit` pobiera zmieniony zdalny opis po wznowieniu synchronizacji. Uruchomienie z katalogu projektu Cargo: `cargo test sync::tests::lost_reply_survives_restart_then_downloads_remote_edit`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.
