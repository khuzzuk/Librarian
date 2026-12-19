# UC-004 — Plan eksportu

[Specyfikacja](spec.md) · [Decyzja o synchronizacji](../../../../adr/0003-synchronizacja.md)

- [ ] Uzgodnić obsługę konfliktów i niezakończonych zapisów.
- [ ] Powiązać zapis lokalnej zmiany z eksportem na konto.
- [ ] KA-01 — Zmienić tytuł w programie i sprawdzić wynik na koncie testowym. Powtórzyć dla zmiany tagu.

Wyniki prób zapisano poniżej.

- [ ] KA-02 — Zmienić lokalnie tytuł, a na koncie tag tej samej publikacji. Sprawdzić wynik operacji dla obu kolejności edycji, porównując wszystkie pola i tagi z późniejszą wersją. [ADR-0004](../../../../adr/0004-nowsza-wersja-opisu.md)

- [ ] KA-03 — Odłączyć sieć, poprawić opis i ponownie uruchomić program. Potwierdzić zapis lokalny, przywrócić sieć i sprawdzić wynik na koncie bez klikania „Odśwież”. Powtórzyć z nowszą edycją na koncie. [ADR-0008](../../../../adr/0008-eksport-offline.md)

## Weryfikacja implementacji

Test `zotero::push::tests::lost_creation_and_update_reconcile_to_one_remote_item` potwierdza pojedynczy opis po utracie odpowiedzi. Uruchomienie z katalogu projektu Cargo: `cargo test zotero::push::tests::lost_creation_and_update_reconcile_to_one_remote_item`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.
